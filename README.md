# yew_icons

[![Icons Gallery]][gallery] [![Latest Version]][crates.io]

[icons gallery]: https://img.shields.io/badge/gallery-passing-brightgreen
[gallery]: https://finnbear.github.io/yew_icons/
[latest version]: https://img.shields.io/crates/v/yew_icons.svg
[crates.io]: https://crates.io/crates/yew_icons

This crate makes it easy to use [SVG icons](https://finnbear.github.io/yew_icons/) from the following collections (more may be added in the future):

| Icon Set             | License           | Variants                   |
| -------------------- | ----------------- | -------------------------- |
| **Bootstrap**        | MIT License       | -                          |
| **Feather**          | MIT License       | Deprecated (use Lucide)    |
| **Font Awesome**     | CC BY 4.0 License | Regular, Solid             |
| **Heroicons**        | MIT License       | Solid, Outline, Mini Solid |
| **Lipis Flag Icons** | MIT License       | -                          |
| **Lucide**           | ISC License       | -                          |
| **Octicons**         | MIT License       | -                          |
| **Simple Icons**     | CC0 License       | -                          |
| *Extra*              | Case-by-case      | -                          |

## Gallery

[![Gallery](assets/gallery_1.jpg)](https://finnbear.github.io/yew_icons/)

<small>\*not all icons included in [gallery](https://finnbear.github.io/yew_icons/).</small>

## Usage

Use the [gallery](https://finnbear.github.io/yew_icons/) to find icons you like, and add them as feature flags.

```toml
# If still using yew 0.19, use yew_icons 0.6.1
# If still using yew 0.20, use yew_icons 0.7.3
# If still using yew 0.21, use yew_icons 0.8.0
# If still using yew 0.22, use yew_icons 0.9.0

[dependencies]
yew_icons = {version = "0.11", features = ["lucide"]}
```

Then, add an `<Icon>` component with the corresponding icon data, optionally specifying a `width`, `height`, and/or `onclick` callback.

```rust
use yew::prelude::*;
use yew_icons::{Icon, IconData};

let _ = html!{
    <>
        <Icon data={IconData::LUCIDE_ARROW_LEFT_CIRCLE}/>
        <Icon data={IconData::LUCIDE_ARROW_UP_CIRCLE} width={"2em".to_owned()} height={"2em".to_owned()}/>
        <Icon data={IconData::LUCIDE_ARROW_RIGHT_CIRCLE} onclick={Callback::from(|_: MouseEvent| {})}/>
    </>
};
```

![example image](assets/example.png)

Note: The icons will inherit their parent's CSS `color`.

## Leafy

Supports [leafy](https://github.com/finnbear/leafy) instead of Yew (the
default):

```toml
yew_icons = { version = "0.11", default-features = false, features = ["leafy", "lucide"] }
```

## 0.9.0 breaking change

To comply with the [new feature flag limit](https://blog.rust-lang.org/2023/10/26/broken-badges-and-23k-keywords.html), `yew_icons` no longer uses a feature per `IconId` enum variant. Instead, use features to enable collections and then use associated constants of `IconData`.

## Feature Flags

Each icon collection must be included with the corresponding feature flag, such as `lucide` or `font_awesome_solid`.

By default, no collections or icons are included. Be warned that including too many icons may result in a `.wasm` binary
that some WebAssembly engines refuse to load, especially in debug mode (see <https://github.com/rustwasm/wasm-pack/issues/981>).

To save space, icon names aren't included in the binary, so `IconData`'s `Debug` implementation doesn't print them. Enable the
`debug_names` feature to include them.

## License

Code is licensed under either of

- Apache License, Version 2.0
  ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license
  ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

Icons are licensed by their respective creators (see above). An license summary is emitted to the DOM for each icon:

```html
<svg data-license="...original license..."></svg>
```

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

### Updating an Icon Collection

```shell
# 1. on first checkout, init submodules:
git submodule update --init --recursive

# 2. update a submodule to latest commit in remote branch:
git submodule update --remote bootstrap

# 3. generate the icons (installs svgo locally, which requires npm), printing the feature flags:
make generate

# 4. copy any new feature flags to the Cargo.toml
```

PR's ideally shouldn't include non-trivial amounts of generated file diffs. Merging and then generating is much easier to review than thousands of generated files.
