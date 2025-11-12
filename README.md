# global-mousemove

[![license](https://img.shields.io/badge/License-MIT-blue.svg?style=flat)](https://github.com/deskulpt-apps/global-mousemove/tree/main/LICENSE)
[![crates.io](https://img.shields.io/crates/v/global-mousemove.svg?color=blue&style=flat)](https://crates.io/crates/global-mousemove)
[![crates.io](https://img.shields.io/crates/dr/global-mousemove?color=blue&style=flat)](https://crates.io/crates/global-mousemove)
[![docs.rs](https://img.shields.io/docsrs/global-mousemove?color=blue&style=flat)](https://docs.rs/global-mousemove)
[![ci](https://img.shields.io/github/actions/workflow/status/deskulpt-apps/global-mousemove/ci.yaml?label=ci&logo=github)](https://github.com/deskulpt-apps/global-mousemove/actions/workflows/ci.yaml)

A minimal library to listen for global mousemove events. Supports Linux (X11), macOS, and Windows.

## Install

Add the following to your `Cargo.toml`:

```toml
[dependencies]
global-mousemove = "0.1.1"
```

## Usage

Listen for global mousemove events and print out the coordinates:

```rust
let _ = global_mousemove::listen(|event| {
    println!("Mouse: ({}, {})", event.x, event.y,);
});
```

See more information in the [documentation](https://docs.rs/global-mousemove). See more examples in the `examples/` directory.

## Contributing

Feel free to open issues to report bugs or request features and improvements. Pull requests are also welcome, though for larger changes it would be generally better to open an issue for discussion first.

## License

Copyright (c) 2025 The Deskulpt Development Team; this project is released under the [MIT License](https://github.com/deskulpt-apps/global-mousemove/tree/main/LICENSE).

## Attribution

This library is inspired by [rdev](https://github.com/Narsil/rdev). Please check it out if you need to listen fr other types of global input events, simulate input events, or need more advanced features.
