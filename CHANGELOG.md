# Changelog

## [0.3.0](https://github.com/laser-zentrale-de/lasergraph-show-control/compare/v0.2.0...v0.3.0) (2026-12-20)


### Features

* **release:** ship macos build as dmg app bundle ([11e9140](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/11e9140ff045fb98617db03e903d26c238ada826))


### Bug Fixes

* **installer:** move start menu shortcut into its own component ([927ed9a](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/927ed9a510322ff1b621ab98edaa9648ff0c7091))

## [0.2.0](https://github.com/laser-zentrale-de/lasergraph-show-control/compare/v0.1.0...v0.2.0) (2026-12-20)


### Features

* add basic iced-rs window for show control ([0019108](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/00191084e0680bb40e387065083d1f9d37ef74d2))
* add starting components header, body and footer ([2f4748e](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/2f4748e43cce6709eefe344350fa49aa5f66a0ad))
* cargo init ([7bcedb4](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/7bcedb4b7c5fb3139d93b436a758d9dc53a69e2b))
* **dsp:** send command lines and reachability checks over tcp ([ac292a0](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/ac292a02e1eb0b071e371239f70b90f78eb98363))
* **grid:** scale button labels with cell size ([5cbafe6](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/5cbafe6774312dee5f1513745d817ea57549724e))
* **model:** add grid size parsing ([450f50d](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/450f50d033d54f4559253517277d68a8951c470d))
* **model:** add overall dsp status and group resolution ([a3a9aaf](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/a3a9aaff7dac5ffa1b16f48a8e64da8744c27cbd))
* **model:** add show data model with toml load and save ([f04ec9b](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/f04ec9bbfe7cbf9beaab1ce3f3855aec0e6e5f39))
* **model:** add theme preference to application settings ([8649206](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/86492066e8ca10a02e5a7abec7ab8bd3648986b5))
* **model:** add, replace, and remove buttons in grid cells ([6b9efce](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/6b9efce35193fc7544d94b7599e11e0fa91d63d2))
* **model:** move and swap buttons between grid cells ([5e03f16](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/5e03f16425509f3140249a2eba8bf200ea3e1556))
* **model:** place buttons in grid cells ([b6978eb](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/b6978eb6bbcdf67a28419ef47a1b77ba7a36cf20))
* **model:** replace dsp host with an ipv4 ip_address ([0327b0c](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/0327b0c456f6012c477558870d67bd32da2b3280))
* **release:** add windows installer with app icon ([9d7181d](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/9d7181daaf0c1047490f8db585040dcaba0716fa))
* **settings:** add settings dialog for show name, dsps, and groups ([8db7e87](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/8db7e8703524fe7dc5651823e5290c02e159fcb7))
* **show:** add auto-save, unsaved changes dialog, and quit ([502e9dd](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/502e9dd0e516d9450110da8ac9656c53d6b3d5e2))
* **show:** add new, open, save, and restoring the last show ([dabb6aa](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/dabb6aa22ede38f3a22ee9118308eb946b63e494))
* **theme:** add full logo, external link, and link color ([b6c042a](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/b6c042aa062101eb1352f2caf88d3d9cdf8d1999))
* **theme:** add laser-zentrale logo files and logo mark ([1a7ac1f](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/1a7ac1f01e8a6ab4429f76f0ddc91e685cc4172b))
* **theme:** add light laser-zentrale theme ([343215e](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/343215edb5150f1ab1347fcc80f033c91bb2e12f))
* **theme:** add lz-ui design crate with theme and fonts ([c7b8175](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/c7b81750368929125d100b1b8728f4784df272dc))
* **ui:** add about dialog ([2308d89](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/2308d890aff77a36f8c5be36ae02bb7d68234498))
* **ui:** add button editor for creating, editing, and deleting buttons ([5573259](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/55732596fe64edc2d5a6879e8c0b87a61cd3d366))
* **ui:** add button grid and trigger buttons in play mode ([51ecd6f](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/51ecd6f0c10628adc7d635c48dc98729643a5b50))
* **ui:** add command button component ([8511210](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/85112102d00ebe7933df8ada24f47ea3c5142eb3))
* **ui:** add dsp status indicator, initial check, and sending ([e008130](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/e00813053ca6a70810b147b61b14bcb08d94f19e))
* **ui:** add hover highlight and scalable label size to command button ([1c90a14](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/1c90a14a5865bcaa8408076ca7a056117f1b1605))
* **ui:** add main window with menus, mode switch, and messages ([9423353](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/94233532ca04fef60abeab89b5d1d4dc6f924da5))
* **ui:** add view theme menu with auto, dark, and light ([6e704aa](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/6e704aa6770f75516405332c7ca7cb21fd25c4fb))
* **ui:** drag buttons to other cells in edit mode ([ca115b2](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/ca115b26507b5a75f9cfcf802c4f1082c1e34c96))
* **ui:** enter button commands as one text field per line ([4086afe](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/4086afe712f3efb48d956bf6cdda29db92b62bf0))
* **ui:** show buttons in fixed grid cells with grid size dialog and context menu ([58f9b62](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/58f9b627064bc592b1b98a4daeafdb75699ed23a))
* **ui:** show the logo mark in the header ([7575f64](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/7575f64f94a7f51140eb3e7d5d66b2fd628ba4d2))


### Bug Fixes

* **ui:** auto-close error messages and block clicks through messages ([feea5c7](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/feea5c76dc3b7bb57be215bd0e2145e93bca8afd))
* **ui:** hide console window on windows ([8729a61](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/8729a617d90def9fb3a5665bf9da5452f9b9c071))
* **ui:** redraw the button grid after measuring its area ([2594625](https://github.com/laser-zentrale-de/lasergraph-show-control/commit/2594625d8ffb1882def526cc97b0b9f2ada003a5))
