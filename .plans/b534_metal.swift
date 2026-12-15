// Run via b534_metal.sh. Input is the digest-checked external TensorFold shader.
// Keep every NAX operation in place. Only the activation bank differs between arms.
import Foundation
import Metal

struct Refusal: Error, CustomStringConvertible {
    let description: String
    init(_ message: String) { description = message }
}

func check(_ condition: Bool, _ why: String) throws {
    if !condition { throw Refusal(why) }
}

let publish = "threadgroup_barrier(mem_flags::mem_threadgroup);"
let stage = "tf_dsv41_nax_stage_x(wt[1], X, r0, g, a.K, a.R, tid);"
let consume = "xs(wt[1], dextents<int32_t, 2>(32, 64));"
let retire = "if (g + 1u < groups) " + publish
let allocate = "threadgroup bfloat wt[2][64 * 32];"
let liveRows = "if (rr < a.R && cc < a.N) Y["

func once(_ text: String, _ token: String, _ replacement: String) throws -> String {
    let pieces = text.components(separatedBy: token)
    try check(pieces.count == 2, "anchor count changed: \(token)")
    return pieces.joined(separator: replacement)
}

func validate(_ source: String) throws {
    guard let start = source.range(of: "// Partial row tile"),
          let end = source.range(of: "if (r0 + 64u <= a.R && n0", range: start.upperBound..<source.endIndex)
    else { throw Refusal("missing guarded branch") }
    let lines = source[start.upperBound..<end.lowerBound].split(separator: "\n")
        .dropFirst().map { $0.trimmingCharacters(in: .whitespaces) }
    let bankUsers = lines.filter { $0.contains("wt[") }
    try check(bankUsers.count == 4 && bankUsers[0].contains("wt[0]") && bankUsers[1].contains("wt[0]")
        && bankUsers[2] == stage && bankUsers[3].hasSuffix(consume), "unexpected lookahead or bank access")
    guard let producer = lines.firstIndex(of: stage), let last = lines.firstIndex(of: retire)
    else { throw Refusal("missing stage or retire barrier") }
    try check(producer + 2 < last && lines[producer + 1] == publish
        && lines[producer + 2].hasSuffix(consume)
        && lines[(producer + 3)..<last].contains(where: { $0.contains("op_mac.run(xs") })
        && lines[(last + 1)...].allSatisfy { $0 == "}" || $0.isEmpty }, "unsafe activation lifetime")
}

func checkMutants(_ source: String) throws {
    try validate(source)
    for mutation in [
        try once(source, stage, stage + "\nwt[1][tid] = wt[0][tid];"),
        try once(source, stage + "\n      " + publish, stage),
        try once(source, retire, "")
    ] {
        do { try validate(mutation) } catch is Refusal { continue }
        throw Refusal("unsafe source passed lifetime check")
    }
}

func variant(_ original: String, _ banks: Int, _ ctl: Int, _ exposePadding: Bool) throws -> String {
    var body = original
    if banks == 3 {
        body = try once(body, allocate, allocate.replacingOccurrences(of: "wt[2]", with: "wt[3]"))
        for anchor in [stage, consume] {
            body = try once(body, anchor, anchor.replacingOccurrences(of: "wt[1]", with: "wt[2]"))
        }
    }
    if exposePadding {
        // Test-only output visibility. The extra rows are physically allocated in both buffers.
        body = try once(body, liveRows, "if (cc < a.N) Y[")
    }
    return "#define TF_DSV41_NAX_QUALIFIED 1\n#define TF_CTL \(ctl)\n" + body
        + "\n#if !TF_DSV41_NAX\n#error NAX required\n#endif\n"
}

@available(macOS 26.0, *)
func pipeline(_ device: MTLDevice, _ code: String, _ banks: Int) throws -> MTLComputePipelineState {
    let options = MTLCompileOptions()
    options.languageVersion = .version4_0
    options.mathMode = .safe
    let library = try device.makeLibrary(source: code, options: options)
    guard let function = library.makeFunction(name: "tf_dsv41_fp8_mma_f32")
    else { throw Refusal("missing f32 entry") }
    let pipeline = try device.makeComputePipelineState(function: function)
    try check(pipeline.threadExecutionWidth == 32 && pipeline.maxTotalThreadsPerThreadgroup >= 128,
              "four 32-lane simdgroups required")
    try check(pipeline.staticThreadgroupMemoryLength == banks * 4096,
              "expected \(banks * 4096) static bytes, saw \(pipeline.staticThreadgroupMemoryLength)")
    return pipeline
}

func run(_ queue: MTLCommandQueue, _ pipeline: MTLComputePipelineState,
         _ rows: Int, _ groups: Int, _ exposePadding: Bool) throws -> [UInt32] {
    let n = 64, k = 32 * groups, padded = ((rows + 63) / 64) * 64
    // Exact small integer sums. Alternating signs and varying magnitudes expose stale groups.
    var x = [UInt16](repeating: 0x7fc1, count: padded * k)
    var w = [UInt8](repeating: 0, count: n * k)
    let scales = [UInt8](repeating: 127, count: 2 * groups)
    var expected = [UInt32](repeating: 0xdeadbeef, count: padded * n + 64)
    for r in 0..<rows {
        for g in 0..<groups {
            let value = Float(1 + (r + 3 * g) % 7)
            for i in 0..<32 { x[r*k + 32*g + i] = UInt16(value.bitPattern >> 16) }
        }
    }
    for col in 0..<n {
        for g in 0..<groups {
            let code: UInt8 = (col + g) % 3 == 0 ? 0xc0 : 0x38 // E4M3 -2 or +1
            for i in 0..<32 { w[col*k + 32*g + i] = code }
        }
        for r in 0..<rows {
            var sum = 0
            for g in 0..<groups {
                sum += 32 * (1 + (r + 3 * g) % 7) * ((col + g) % 3 == 0 ? -2 : 1)
            }
            expected[r*n + col] = Float(sum).bitPattern
        }
    }
    if exposePadding {
        for i in (rows*n)..<(padded*n) { expected[i] = 0 }
    }
    func buffer<T>(_ values: [T]) throws -> MTLBuffer {
        guard let b = values.withUnsafeBytes({ raw in
            queue.device.makeBuffer(bytes: raw.baseAddress!, length: raw.count, options: .storageModeShared)
        }) else { throw Refusal("buffer allocation failed") }
        return b
    }
    let y = try buffer([UInt32](repeating: 0xdeadbeef, count: expected.count))
    let buffers = try [buffer(x), buffer(w), buffer(scales), y, buffer([UInt32(k), UInt32(n), UInt32(rows)])]
    guard let command = queue.makeCommandBuffer(), let encoder = command.makeComputeCommandEncoder()
    else { throw Refusal("command allocation failed") }
    encoder.setComputePipelineState(pipeline)
    for (i, b) in buffers.enumerated() { encoder.setBuffer(b, offset: 0, index: i) }
    encoder.dispatchThreadgroups(MTLSize(width: 1, height: padded / 64, depth: 1),
                                threadsPerThreadgroup: MTLSize(width: 128, height: 1, depth: 1))
    encoder.endEncoding()
    command.commit()
    command.waitUntilCompleted()
    try check(command.status == .completed, "GPU failure \(String(describing: command.error))")
    let result = Array(UnsafeBufferPointer(start: y.contents().assumingMemoryBound(to: UInt32.self),
                                           count: expected.count))
    if let i = result.indices.first(where: { result[$0] != expected[$0] }) {
        throw Refusal("rows=\(rows) groups=\(groups) index=\(i) saw \(result[i]) expected \(expected[i])")
    }
    return result
}

func main() throws {
    let source = try String(contentsOfFile: CommandLine.arguments[1], encoding: .utf8)
    try checkMutants(source)
    for banks in [2, 3] { _ = try variant(source, banks, 1, true) }
    print("source checks passed, rejected lookahead and both missing barriers")
    if CommandLine.arguments.last == "--source-only" { return }
    guard #available(macOS 26.0, *), let device = MTLCreateSystemDefaultDevice(),
          device.name.contains("Apple M5"), let queue = device.makeCommandQueue()
    else { throw Refusal("requires M5 and macOS 26 or later") }
    print("device=\(device.name) os=\(ProcessInfo.processInfo.operatingSystemVersionString)")
    var count = 0
    for (ctl, expose, sizes) in [(0,false,[63,64,65]), (1,false,[64]), (0,true,[63,65])] {
        let pair = try [2,3].map { try pipeline(device, variant(source, $0, ctl, expose), $0) }
        for rows in sizes {
            for groups in [2,9] {
                let a = try run(queue, pair[0], rows, groups, expose)
                let b = try run(queue, pair[1], rows, groups, expose)
                try check(a == b, "bit mismatch")
                count += 1
                print("pass rows=\(rows) groups=\(groups) TF_CTL=\(ctl) padded_readout=\(expose) bytes=8192/12288")
            }
        }
    }
    try check(count == 12, "incomplete sweep")
    print("PASS \(count) paired NAX cells")
}

do { try main() } catch { print("REFUSED: \(error)"); exit(1) }
