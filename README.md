# YOMI preview

A tiny empty Godot 3.5.1 app that tests touch, sound, saving and our fixed-point fight library (`fight/`) on iPhone. It is unofficial and holds nothing from any game:
no code, art, sound or data. `tools/check_public.py` stops a build that has anything else in it.

Every push to `main` builds an unsigned app (branch `ipa`) and simulator pictures (branch `shots`).

`fight/` is written from scratch. It uses [gdnative](https://crates.io/crates/gdnative) and [fixed_trigonometry](https://crates.io/crates/fixed_trigonometry) (MIT),
[fixed](https://crates.io/crates/fixed) (MIT or Apache 2.0) and [fixed-sqrt](https://crates.io/crates/fixed-sqrt) (Apache 2.0).

Engine: [Godot](https://godotengine.org), MIT licence, https://godotengine.org/license
