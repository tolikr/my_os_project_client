# Сборка

```
cargo build --release
```

# Просмотр получившегося файла

```
rust-objdump -d target/riscv64gc-unknown-none-elf/release/user_app
```

# Чистый бинарный файл

```
rust-objcopy -O binary \
  target/riscv64gc-unknown-none-elf/release/user_app \
  user_app.bin
```
