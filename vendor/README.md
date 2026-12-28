# Vendored libraries

Kept here so that building needs no network beyond Cargo's. The jars are
unchanged; the licenses that do not come inside them are in `licenses/`.

| File                                  | From                                                       | SHA-1                                      | License      |
| ------------------------------------- | ---------------------------------------------------------- | ------------------------------------------ | ------------ |
| `asm-9.11.jar` | `org.ow2.asm:asm`, Maven Central | `2a2c870691d2220eb93492c88fdcd3711ab0fadb` | BSD-3-Clause |
| `asm-analysis-9.11.jar` | `org.ow2.asm:asm-analysis`, Maven Central | `f35f7706e93e0de19c256b3e7e7f43e792a8d571` | BSD-3-Clause |
| `asm-commons-9.11.jar` | `org.ow2.asm:asm-commons`, Maven Central | `07ddfa7d6cee28f627af0bd246ef046e24e1b02a` | BSD-3-Clause |
| `asm-tree-9.11.jar` | `org.ow2.asm:asm-tree`, Maven Central | `2e0298e7c0986f94e161de26d108c78d20547935` | BSD-3-Clause |
| `asm-util-9.11.jar` | `org.ow2.asm:asm-util`, Maven Central | `1d4e8839681014f2530b85a1969eb5b0d8af3dd7` | BSD-3-Clause |
| `class-tweaker-0.3.0.jar` | `net.fabricmc:class-tweaker`, maven.fabricmc.net | `364ac7a79bc6a7eb73ecefe4008e71172ed30a12` | Apache-2.0 |
| `sponge-mixin-0.17.5+mixin.0.8.7.jar` | `net.fabricmc:sponge-mixin`, maven.fabricmc.net | `0cef8519a91129d0c21fa03bb9378f0e8ca810e5` | MIT |
| `mixinextras-fabric-0.5.5.jar` | `io.github.llamalad7:mixinextras-fabric`, Maven Central | `d1055b99c0ab08a8403fe2da3d79ca28e6340a76` | MIT |
| `gson-2.14.0.jar` | `com.google.code.gson:gson`, libraries.minecraft.net | `efc0e34ede4e3204eaefb84a00e55e8c86634382` | Apache-2.0 |
| `log4j-api-2.26.0.jar` | `org.apache.logging.log4j:log4j-api`, libraries.minecraft.net | `ad52af0ecf054a7e3f275a2e180ee06d9c490951` | Apache-2.0 |
| `chicory-compiler-1.7.5.jar` | `com.dylibso.chicory:compiler`, Maven Central | `cb72bb09121bc2c851050ec1f79d829526711fdd` | Apache-2.0 |
| `chicory-log-1.7.5.jar` | `com.dylibso.chicory:log`, Maven Central | `503acdaa21e04525b4296efd81c99bcbd1714842` | Apache-2.0 |
| `chicory-runtime-1.7.5.jar` | `com.dylibso.chicory:runtime`, Maven Central | `6332c301deaf672c9af66238802de149e92a07ee` | Apache-2.0 |
| `chicory-wasm-1.7.5.jar` | `com.dylibso.chicory:wasm`, Maven Central | `8a255bf30da3add492ea8e4e282b1fcc26fef078` | Apache-2.0 |

Gson and Log4j are only compiled against: the game brings its own.

`fabric-loader/` holds the public API of
[Fabric Loader](https://github.com/FabricMC/fabric-loader) 0.20.1 (commit
`cb9523b`) and its version rules, as sources and unchanged, under Apache-2.0
(`fabric-loader/LICENSE`). Mods are compiled against these classes, so they
must keep their names and behavior. The rest of the loader is kubers' own.

The letters of the window that sets kubers up are
[Poppins](https://github.com/itfoundry/Poppins), in `crates/kubers-look/fonts`,
unchanged and under the SIL Open Font License 1.1 (`OFL.txt` there).

The icons of windows are from [Lucide](https://lucide.dev) 1.96.0, in
`crates/kubers-look/icons`, under the ISC License (`LICENSE` there). They are drawn in
white here, to take on any color, and `play.svg` is filled.
