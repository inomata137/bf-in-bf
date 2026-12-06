# bf-in-bf

Brainf\**k interpreter written in Brainf**k.

```sh
# compile interpreter
cargo run --bin generate-interpreter

# run hello-world in an interpreter (Rust)
cargo run --bin run -- ./bf/hello-world.b

# run hello-world in an interpreter (BF) in an interpreter (Rust)
cargo run --bin run -- ./bf/interpreter.b ./bf/hello-world.b
```
