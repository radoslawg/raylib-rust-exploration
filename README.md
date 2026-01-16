# Raylib experiments in Rust

Some experiments in learning Raylib and Rust. Also my attempt at understanding ECS and Composition over Inheritance principle.

## Build

use `cargo build` . However on Windows `clang.dll` or `libclang.dll` is required. It can be downloaded from https://github.com/vovkos/llvm-package-windows/releases/clang-master . Also set environment variable 

```powershell
$Env:LIBCLANG_PATH=d:\
```

Not sure about other OSes

## Run

Ofcourse `cargo run` will run the application.

You will need to supply your own assets. In this case 'assets/mage.png' is required. 
