# Rust

[docs.rs/lnu-elytra](https://docs.rs/lnu-elytra)

[crates.io/lnu-elytra](http://crates.io/crates/lnu-elytra)

安装Rust工具链 [安装 Rust](https://rust-lang.org/zh-CN/tools/install/)

```sh
git clone https://github.com/mcitem/lnuElytra
cd lnuElytra
# 编辑 examples/src/bin/quick-start.rs
cargo run -p lnu-elytra-examples --bin quick-start
```

## 异步 API

### 安装

```sh
cargo add tokio -F macros,rt-multi-thread
cargo add lnu-elytra
```

### 使用

<<< @/../examples/src/bin/quick-start.rs

## 阻塞 API

同步程序启用 `blocking` 后，使用 `lnu_elytra::blocking::Client`。

```sh
cargo add lnu-elytra -F blocking
```

<<< @/../examples/src/bin/blocking.rs

::: danger 不要在`tokio`的异步环境中使用阻塞客户端，这会引起panic
Cannot start a runtime from within a runtime. This happens because a function (like `block_on`) attempted to block the current thread while the thread is being used to drive asynchronous tasks.
:::

### 最佳实践

<<< @/../examples/src/bin/best.rs
