cd /tmp && cp /w/*.rs . && rustc --version && (ldd --version 2>&1 | head -1)
rustc -O --edition 2024 --crate-type cdylib -C target-feature=-crt-static -o libplug.so lib.rs && rustc -O --edition 2024 --crate-type cdylib -C target-feature=-crt-static --cfg fini -o libplugf.so lib.rs && rustc -O --edition 2024 -C target-feature=-crt-static -o m main.rs
echo "atexit only:"; ./m ./libplug.so; echo "  exit status $?"
echo "atexit + fini_array:"; ./m ./libplugf.so; echo "  exit status $?"
rustc -O --edition 2024 -o s seal.rs && ./s
