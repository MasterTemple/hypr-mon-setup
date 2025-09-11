Easily switch between monitor setups on Hyprland

Use [CEL](https://github.com/google/cel-spec) to query monitor properties.

### Basic Installation

```bash
cargo install --git https://github.com/MasterTemple/hypr-mon-setup
```

### Developer Installation

```bash
git clone https://github.com/MasterTemple/hypr-mon-setup
cd hypr-mon-setup
cargo install --path .
```

### Config

All files belong in `~/.config/hypr-mon-setup/setups/`

#### Full Example

<details>

<summary>Example `.toml` file</summary>

```toml
name = "MSI - 2 External Monitors"

[[monitors]]
where = 'mon.serial == "NDMRP354AACU"'
height = 1080
width = 1920
x = 0.0
y = 0.0
scale = 1.0
transform = "Up"
workspaces = [
    1,
    2,
    3,
    4,
    5,
    6,
    7,
    8,
    9,
    10,
]

[[monitors]]
where = 'mon.serial == "174R725VAT3U"'
height = 1080
width = 1920
x = 1920.0
y = -540.0
scale = 1.0
transform = "Right"
workspaces = [
    11,
    12,
    13,
    14,
    15,
    16,
    17,
    18,
    19,
    20,
]

[[monitors]]
where = 'mon.model == "LQ156M1JW03"'
disabled = true
```

</details>

#### Enabled

```toml
[[monitors]]
where = 'mon.serial == "NDMRP354AACU"'
height = 1080
width = 1920
x = 0.0
y = 0.0
scale = 1.0
transform = "Up"
workspaces = [
    1,
    2,
    3,
    4,
    5,
    6,
    7,
    8,
    9,
    10,
]
```

#### Mirrored

```toml
[[monitors]]
where = 'mon.serial == "174R725VAT3U"'
mirror = 'mon.serial == "NDMRP354AACU"'
```

#### Disabled

```toml
[[monitors]]
where = 'mon.model == "LQ156M1JW03"'
disabled = true
```

