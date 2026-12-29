// The caller supplies a packet exclusively owned by the producer.
fn scene_draw(out: &[[f32; 4]], instances: &mut Vec<[f32; 4]>) {
    instances.clear();
    instances.extend(out.iter().map(|i| [i[0], i[1], i[2], i[3] * 2.0]));
}

#[test]
fn renderer_reuses_capacity_without_stale_instances() {
    let mut packet = Vec::with_capacity(4);
    let storage = packet.as_ptr();
    scene_draw(&[[1.; 4], [2.; 4]], &mut packet);
    assert_eq!(packet, [[1., 1., 1., 2.], [2., 2., 2., 4.]]);
    scene_draw(&[[3.; 4]], &mut packet);
    assert_eq!(packet, [[3., 3., 3., 6.]]);
    scene_draw(&[], &mut packet);
    assert_eq!(packet.as_slice(), &[] as &[[f32; 4]]);
    assert_eq!(storage, packet.as_ptr());
}
