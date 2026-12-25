# Changelog

All notable changes to this project will be documented in this file.

The format is based on Keep a Changelog:
<https://keepachangelog.com/en/1.1.0/>

This project follows Semantic Versioning:
<https://semver.org/>

## [1.55.1](https://github.com/dvalfrid/rigstats/compare/v1.55.0...v1.55.1) (2026-12-25)


### Bug Fixes

* **media:** replace Apple Music's placeholder cover with the real one ([#789](https://github.com/dvalfrid/rigstats/issues/789)) ([aa374df](https://github.com/dvalfrid/rigstats/commit/aa374dffbb4941e6a566b3b918c4e63c58f8c911)), refs [#787](https://github.com/dvalfrid/rigstats/issues/787)

## [1.55.0](https://github.com/dvalfrid/rigstats/compare/v1.54.0...v1.55.0) (2026-12-18)


### Features

* **dashboard:** Now Playing in the desktop background, transparent if you like ([#751](https://github.com/dvalfrid/rigstats/issues/751)) ([afcafcc](https://github.com/dvalfrid/rigstats/commit/afcafcc28d97703e89cbc5c705313076888bf642))
* **dashboard:** Now Playing on a screen of its own ([#749](https://github.com/dvalfrid/rigstats/issues/749)) ([c31f467](https://github.com/dvalfrid/rigstats/commit/c31f4677c04281f396a90338e4c4157e7f5d09e3)), closes [#737](https://github.com/dvalfrid/rigstats/issues/737)
* **dashboard:** screen panels on the Desktop page, each with its own spectrum ([#758](https://github.com/dvalfrid/rigstats/issues/758)) ([e3c814a](https://github.com/dvalfrid/rigstats/commit/e3c814a302878d697f21378dedcb93b943bccdd6))


### Bug Fixes

* **disk:** read the temperature of a drive behind Intel RST/VMD ([#762](https://github.com/dvalfrid/rigstats/issues/762)) ([20997c7](https://github.com/dvalfrid/rigstats/commit/20997c7ad7841745c1cb381414268fda859d036e))
* **header:** show the ASUS logo on an ASUS PC that isn't ROG ([#764](https://github.com/dvalfrid/rigstats/issues/764)) ([5570e7d](https://github.com/dvalfrid/rigstats/commit/5570e7d0ecda94bb1897a207ca51d41480948093))
* **media:** a browser video no longer takes over from music that plays ([#760](https://github.com/dvalfrid/rigstats/issues/760)) ([4044d55](https://github.com/dvalfrid/rigstats/commit/4044d55b2e45735b67b3cf45128cb716cbb27547))

## [1.54.0](https://github.com/dvalfrid/rigstats/compare/v1.53.0...v1.54.0) (2026-11-14)


### Features

* **dashboard:** a Now Playing panel with the cover, title, artist and album ([#727](https://github.com/dvalfrid/rigstats/issues/727)) ([80919d2](https://github.com/dvalfrid/rigstats/commit/80919d2e407c9e91260810782df48a382c91ca1a)), closes [#718](https://github.com/dvalfrid/rigstats/issues/718)
* **dashboard:** a ring and a pulse ring around the Now Playing cover ([#736](https://github.com/dvalfrid/rigstats/issues/736)) ([ab6110e](https://github.com/dvalfrid/rigstats/commit/ab6110e7bf8b0e08ddd9217a0b5b2b067e2e15bf))
* **dashboard:** a small spectrum on the compact Now Playing panel's title row ([#739](https://github.com/dvalfrid/rigstats/issues/739)) ([7b4b700](https://github.com/dvalfrid/rigstats/commit/7b4b700ec762e875288a70eb87b177674ad87c74))
* **dashboard:** a spectrum in the Now Playing panel, per profile ([a28e4e5](https://github.com/dvalfrid/rigstats/commit/a28e4e58d530ffc1d251c64f7b1eb2cc9045dd9c)), closes [#719](https://github.com/dvalfrid/rigstats/issues/719)
* **dashboard:** a star field and an oscilloscope for the spectrum ([#735](https://github.com/dvalfrid/rigstats/issues/735)) ([cbebe78](https://github.com/dvalfrid/rigstats/commit/cbebe78d26334fd89f4122732c136f0d2369ca49))
* **dashboard:** more room for the ring and pulse ring around the cover ([#740](https://github.com/dvalfrid/rigstats/issues/740)) ([ce67b8b](https://github.com/dvalfrid/rigstats/commit/ce67b8b561fbc8d40805517c5230e987ff5d394c)), closes [#732](https://github.com/dvalfrid/rigstats/issues/732)
* **dashboard:** seven spectrum styles and a gradient, per profile ([#734](https://github.com/dvalfrid/rigstats/issues/734)) ([f53f71f](https://github.com/dvalfrid/rigstats/commit/f53f71f277bc8214805581f51af71c4563f8f6e8))


### Bug Fixes

* **control:** write the lighting again at 3, 10 and 30 s after a wake ([#726](https://github.com/dvalfrid/rigstats/issues/726)) ([408304e](https://github.com/dvalfrid/rigstats/commit/408304eba1992d4a88e983ee6caf7731daebba7f))
* **dashboard:** the Now Playing cover stays opaque at a low panel opacity ([#731](https://github.com/dvalfrid/rigstats/issues/731)) ([48abdba](https://github.com/dvalfrid/rigstats/commit/48abdba5bbff2307b9ccd1d4c58a37d7cc95cd34)), closes [#730](https://github.com/dvalfrid/rigstats/issues/730)
* **dashboard:** the star field's layout hash is no salt ([#741](https://github.com/dvalfrid/rigstats/issues/741)) ([bdde54f](https://github.com/dvalfrid/rigstats/commit/bdde54feac3ba9fe32ed57556c2ee086938605ee)), closes [#732](https://github.com/dvalfrid/rigstats/issues/732)
* **spectrum:** follow a new default output ([#748](https://github.com/dvalfrid/rigstats/issues/748)) ([63e2297](https://github.com/dvalfrid/rigstats/commit/63e2297f03c344a5260b2bc5398f55e4dd0280b2)), closes [#747](https://github.com/dvalfrid/rigstats/issues/747)
* **tools:** find OpenRGB's ASUS detector files after their reorganisation ([#723](https://github.com/dvalfrid/rigstats/issues/723)) ([cb43edd](https://github.com/dvalfrid/rigstats/commit/cb43edd5b83a050db2a9148c3454b00d91172db0)), closes [#722](https://github.com/dvalfrid/rigstats/issues/722)
* **wallpaper:** a panel turned on while running gets its data ([#729](https://github.com/dvalfrid/rigstats/issues/729)) ([f739b7f](https://github.com/dvalfrid/rigstats/commit/f739b7f21e5f00217c7abcd910830657316dcd4b)), closes [#728](https://github.com/dvalfrid/rigstats/issues/728)

## [1.53.0](https://github.com/dvalfrid/rigstats/compare/v1.52.0...v1.53.0) (2026-10-31)


### Features

* **about:** a small coffee-cup icon by the Support link ([#651](https://github.com/dvalfrid/rigstats/issues/651)) ([fb3be0d](https://github.com/dvalfrid/rigstats/commit/fb3be0d0a69f39bbf14cac64d9fd7e3006a6b1a2)), closes [#650](https://github.com/dvalfrid/rigstats/issues/650)
* **about:** a Support link to Buy Me a Coffee ([#642](https://github.com/dvalfrid/rigstats/issues/642)) ([78cfd8d](https://github.com/dvalfrid/rigstats/commit/78cfd8d72b3bb1ce01c4ac8a7af4d75acc204cfc)), closes [#631](https://github.com/dvalfrid/rigstats/issues/631)
* **lighting:** Corsair M65 RGB Ultra and MM700 (V2 protocol), not yet verified ([#634](https://github.com/dvalfrid/rigstats/issues/634)) ([77063f5](https://github.com/dvalfrid/rigstats/commit/77063f53546e67985dcf18be7770d24f159c7bef))
* **peripherals:** battery of the SteelSeries Arctis Nova Pro Wireless ([#623](https://github.com/dvalfrid/rigstats/issues/623)) ([239df3f](https://github.com/dvalfrid/rigstats/commit/239df3f2c0a55363616ce59568abc5fd5eb729d8)), closes [#621](https://github.com/dvalfrid/rigstats/issues/621)
* **wallpaper:** floating panels in the desktop background ([#662](https://github.com/dvalfrid/rigstats/issues/662)) ([12a1791](https://github.com/dvalfrid/rigstats/commit/12a179106c32bdf2a05a50244a0a41213b77a4d7)), closes [#170](https://github.com/dvalfrid/rigstats/issues/170)


### Bug Fixes

* **app:** window titles say RIGStats ([#644](https://github.com/dvalfrid/rigstats/issues/644)) ([55f739f](https://github.com/dvalfrid/rigstats/commit/55f739fe70a98afb6f1611a5b09fd30f8a6e7841)), closes [#643](https://github.com/dvalfrid/rigstats/issues/643)
* **build:** a release candidate's app and service name the RC, not the last release ([#694](https://github.com/dvalfrid/rigstats/issues/694)) ([ed967c4](https://github.com/dvalfrid/rigstats/commit/ed967c41611d72027d26af259387771179c8d47c))
* **clock:** centre the update badge in the compact layout and draw its arrow ([#686](https://github.com/dvalfrid/rigstats/issues/686)) ([70e10c1](https://github.com/dvalfrid/rigstats/commit/70e10c1a84d0b70047c10f46a51617f62641eaf2)), closes [#685](https://github.com/dvalfrid/rigstats/issues/685)
* **control:** a preview ends the retry before it; cap and check saved profiles ([#684](https://github.com/dvalfrid/rigstats/issues/684)) ([62312ed](https://github.com/dvalfrid/rigstats/commit/62312eda81d396901f2b05bd658ea00105a2fbac)), closes [#678](https://github.com/dvalfrid/rigstats/issues/678)
* **control:** say so when a change can't be sent to the service ([#683](https://github.com/dvalfrid/rigstats/issues/683)) ([bd32a23](https://github.com/dvalfrid/rigstats/commit/bd32a233952f5ed7d84a9724ef17f2e032eecea6)), closes [#677](https://github.com/dvalfrid/rigstats/issues/677)
* **display:** the dashboard follows its screen when a game changes the resolution ([#691](https://github.com/dvalfrid/rigstats/issues/691)) ([7891f41](https://github.com/dvalfrid/rigstats/commit/7891f417c1f168faa3c5610577ba6eb87b4fddf9)), closes [#690](https://github.com/dvalfrid/rigstats/issues/690)
* **lighting:** say on the device's row when an effect shows as a steady colour ([#660](https://github.com/dvalfrid/rigstats/issues/660)) ([4362494](https://github.com/dvalfrid/rigstats/commit/4362494ec5081296ab1d138c1af1107922b35103)), closes [#659](https://github.com/dvalfrid/rigstats/issues/659)
* **lighting:** write the profile's lighting again after sleep ([#672](https://github.com/dvalfrid/rigstats/issues/672)) ([78b9198](https://github.com/dvalfrid/rigstats/commit/78b919876cd44b8541caa9cce3479a3bb681e10b)), closes [#670](https://github.com/dvalfrid/rigstats/issues/670)
* **net:** skip adapter filter bindings when picking the interface ([#669](https://github.com/dvalfrid/rigstats/issues/669)) ([981f479](https://github.com/dvalfrid/rigstats/commit/981f479a8573aecae739dbdf0867731653bf09c8)), closes [#668](https://github.com/dvalfrid/rigstats/issues/668)
* **roadmap:** read gh output as UTF-8 in the sync script ([#654](https://github.com/dvalfrid/rigstats/issues/654)) ([f2a4827](https://github.com/dvalfrid/rigstats/commit/f2a48279b09d8843a9cdda26547e299c7155702e)), closes [#653](https://github.com/dvalfrid/rigstats/issues/653)
* **security:** load vendor DLLs from System32 only, and check the pipe client's kernel image path ([#681](https://github.com/dvalfrid/rigstats/issues/681)) ([bb18d84](https://github.com/dvalfrid/rigstats/commit/bb18d8408a93a41e95f83b36f7b8531120ee3d8e)), closes [#675](https://github.com/dvalfrid/rigstats/issues/675)
* **service:** key file born restricted, dump folder cleaned, HID handle not leaked ([#692](https://github.com/dvalfrid/rigstats/issues/692)) ([e17274b](https://github.com/dvalfrid/rigstats/commit/e17274b2170c5df0bac36e30f310051fa0ca4d31))
* **sessions:** an OS lock on the sessions index, never taken over ([#699](https://github.com/dvalfrid/rigstats/issues/699)) ([5a20a21](https://github.com/dvalfrid/rigstats/commit/5a20a21023cea6f5c9d7d4f1f1ae0ebf28ca9a84))
* **settings:** keep a settings file that doesn't parse, and every field that does ([#682](https://github.com/dvalfrid/rigstats/issues/682)) ([d7bf6c2](https://github.com/dvalfrid/rigstats/commit/d7bf6c20ea167aed04d8199de82ff506bc4703eb)), closes [#676](https://github.com/dvalfrid/rigstats/issues/676)
* **wallpaper:** the dashboard in the same place in every window layer ([#667](https://github.com/dvalfrid/rigstats/issues/667)) ([d26f0ee](https://github.com/dvalfrid/rigstats/commit/d26f0eea1cbcaf0db92d88274ef9ca16abaaf272))

## [1.52.0](https://github.com/dvalfrid/rigstats/compare/v1.51.0...v1.52.0) (2026-10-27)


### Features

* **dashboard:** a compact layout for every panel ([#605](https://github.com/dvalfrid/rigstats/issues/605)) ([6d2c5dc](https://github.com/dvalfrid/rigstats/commit/6d2c5dc408c7f90f81d12323fb6ab5bfdc2813fb))
* **dashboard:** a compact style for the CPU, GPU, RAM and Network panels ([#598](https://github.com/dvalfrid/rigstats/issues/598)) ([887d6e8](https://github.com/dvalfrid/rigstats/commit/887d6e83eeee2629933197a11ee7e6e4afd337e1))
* **dashboard:** floating panels, their size and positions per Control Center profile ([#600](https://github.com/dvalfrid/rigstats/issues/600)) ([432296c](https://github.com/dvalfrid/rigstats/commit/432296c69ecdc4a599b104f0eafc549e26788143))
* **settings:** change or turn off the global shortcuts ([#589](https://github.com/dvalfrid/rigstats/issues/589)) ([6dc2927](https://github.com/dvalfrid/rigstats/commit/6dc2927919e9deaaa1502b17ced835f0b99e4ff4)), closes [#569](https://github.com/dvalfrid/rigstats/issues/569)
* **settings:** choose the space between panels ([#608](https://github.com/dvalfrid/rigstats/issues/608)) ([52bcf06](https://github.com/dvalfrid/rigstats/commit/52bcf06fe98c3173bd3b58b5e10e4729d851ab5a)), closes [#606](https://github.com/dvalfrid/rigstats/issues/606)
* **settings:** shortcuts for the tray menu's actions ([#595](https://github.com/dvalfrid/rigstats/issues/595)) ([6615600](https://github.com/dvalfrid/rigstats/commit/66156007ba0508191fcc86897db74c002449f9e2))
* **settings:** turn off the profile-switch notifications ([#602](https://github.com/dvalfrid/rigstats/issues/602)) ([358cfba](https://github.com/dvalfrid/rigstats/commit/358cfbab57f9db45069c55a929c2feb095c877cb)), closes [#601](https://github.com/dvalfrid/rigstats/issues/601)


### Bug Fixes

* **dashboard:** panel text can no longer be selected ([#616](https://github.com/dvalfrid/rigstats/issues/616)) ([a780dc2](https://github.com/dvalfrid/rigstats/commit/a780dc2d8f7885234f69ab067208512f4da94067)), closes [#615](https://github.com/dvalfrid/rigstats/issues/615)
* **dashboard:** white, larger values in the compact panels ([#603](https://github.com/dvalfrid/rigstats/issues/603)) ([f032a2a](https://github.com/dvalfrid/rigstats/commit/f032a2ad5a26ce207524c944d8fd2d6369ff0a63))
* **gpu:** Intel GPUs show their load ([#619](https://github.com/dvalfrid/rigstats/issues/619)) ([64b98c5](https://github.com/dvalfrid/rigstats/commit/64b98c5e546d2e95fb2989db5bba58da483c597e)), closes [#618](https://github.com/dvalfrid/rigstats/issues/618)
* **lighting:** only the user at the screen's Dynamic Lighting setting counts ([#637](https://github.com/dvalfrid/rigstats/issues/637)) ([761a90c](https://github.com/dvalfrid/rigstats/commit/761a90c9b8ed131369f5816d232467f3a1498b47)), closes [#636](https://github.com/dvalfrid/rigstats/issues/636)
* **log:** bound rigstats-debug.log while running and limit the gpu change line ([a2594a9](https://github.com/dvalfrid/rigstats/commit/a2594a98a0bbd2eaa9008435c0958c31a050feae)), closes [#563](https://github.com/dvalfrid/rigstats/issues/563)
* **motherboard:** compact panel drops VCORE on boards without a Vcore rail ([#612](https://github.com/dvalfrid/rigstats/issues/612)) ([739436e](https://github.com/dvalfrid/rigstats/commit/739436e163b8373c130587535f545dba2c784198)), closes [#611](https://github.com/dvalfrid/rigstats/issues/611)
* **sidecar:** SATA and USB drive temperatures are read ([#610](https://github.com/dvalfrid/rigstats/issues/610)) ([9a490c5](https://github.com/dvalfrid/rigstats/commit/9a490c5c8aa12c65810e88035d8c09d6aa6d9329))
* **wallpaper:** floating panels no longer leave a dark empty window ([#626](https://github.com/dvalfrid/rigstats/issues/626)) ([9aa7e9a](https://github.com/dvalfrid/rigstats/commit/9aa7e9a75bcd149979a50d4fa567ca35075dc5b4))
* **wallpaper:** log a WorkerW retry instead of a false attach failure ([#617](https://github.com/dvalfrid/rigstats/issues/617)) ([9f2a795](https://github.com/dvalfrid/rigstats/commit/9f2a795c99d80ea5a67ed68752ebf3b758f8f3a5)), closes [#579](https://github.com/dvalfrid/rigstats/issues/579)

## [1.51.0](https://github.com/dvalfrid/rigstats/compare/v1.50.0...v1.51.0) (2026-10-23)


### Features

* **diagnostics:** add the sensor tree as read when the ZIP is collected ([#558](https://github.com/dvalfrid/rigstats/issues/558)) ([0a3396f](https://github.com/dvalfrid/rigstats/commit/0a3396fa453c1a5a162f2b57b3b22829b91b1ba5))
* **diagnostics:** what the dashboard shows, when a GPU reading drops, driver resets and sleep ([#562](https://github.com/dvalfrid/rigstats/issues/562)) ([0544c0b](https://github.com/dvalfrid/rigstats/commit/0544c0b1cce600b874fd3e393d79caecb8c3fae7)), closes [#559](https://github.com/dvalfrid/rigstats/issues/559)
* **gpu:** show when the chosen graphics card isn't read ([#531](https://github.com/dvalfrid/rigstats/issues/531)) ([5122944](https://github.com/dvalfrid/rigstats/commit/51229442eb34fd3cb465679236615a7a37879ece)), closes [#528](https://github.com/dvalfrid/rigstats/issues/528)
* **lighting:** drive Razer, HyperX and SteelSeries devices on their own protocols ([#524](https://github.com/dvalfrid/rigstats/issues/524)) ([18ee297](https://github.com/dvalfrid/rigstats/commit/18ee297c3e9602dc24d97e74fa053b1074e88641))
* **release:** thank the contributors by name on the GitHub release ([#504](https://github.com/dvalfrid/rigstats/issues/504)) ([d702cb7](https://github.com/dvalfrid/rigstats/commit/d702cb7f96f972c2102d2695bd94f2ea0e35fb7d))
* **status:** show a global shortcut another program already holds ([#570](https://github.com/dvalfrid/rigstats/issues/570)) ([5747e52](https://github.com/dvalfrid/rigstats/commit/5747e520a4fe5b5409efe74e78bb659bbee5c66b)), closes [#568](https://github.com/dvalfrid/rigstats/issues/568)
* **updates:** an update channel for release candidates ([#536](https://github.com/dvalfrid/rigstats/issues/536)) ([5812e52](https://github.com/dvalfrid/rigstats/commit/5812e52751e6ab25af60dead08505421a280523e))


### Bug Fixes

* **gpu:** handle an empty engine type in GPU Engine instance names ([#521](https://github.com/dvalfrid/rigstats/issues/521)) ([c9ba6c3](https://github.com/dvalfrid/rigstats/commit/c9ba6c3b17b0760fbe330c3e84e14d7f74e84f53))
* **gpu:** leave USB display adapters out of the GPU list ([#577](https://github.com/dvalfrid/rigstats/issues/577)) ([f4587ba](https://github.com/dvalfrid/rigstats/commit/f4587bab1bbc663b9616800decf420902d29a6a9))
* **header:** drop the profile chip's dot and keep its size on hover ([#567](https://github.com/dvalfrid/rigstats/issues/567)) ([44c5ff6](https://github.com/dvalfrid/rigstats/commit/44c5ff6ddac5e5c56cd5c7a1be7d2a0f56400cb2)), closes [#566](https://github.com/dvalfrid/rigstats/issues/566)
* **installer:** start RIGStats as the signed-in user, not the account that approved UAC ([#555](https://github.com/dvalfrid/rigstats/issues/555)) ([9d60623](https://github.com/dvalfrid/rigstats/commit/9d60623b04458bc986f06e6ae30239a53777d4a7)), closes [#416](https://github.com/dvalfrid/rigstats/issues/416)
* **lighting:** drive LampArrays without an intensity channel, and wait out Razer's "not taken up yet" ([#539](https://github.com/dvalfrid/rigstats/issues/539)) ([2b352b2](https://github.com/dvalfrid/rigstats/commit/2b352b2c406e561fccc2fcb7b63d80e5c074dbdb)), closes [#537](https://github.com/dvalfrid/rigstats/issues/537) [#538](https://github.com/dvalfrid/rigstats/issues/538)
* **ram:** show the real data rate on boards that report the speed in MHz ([#520](https://github.com/dvalfrid/rigstats/issues/520)) ([267e2aa](https://github.com/dvalfrid/rigstats/commit/267e2aacc4f8f23d30946ce852283dc81533dd02))
* **release:** hold a new release back until its installer and latest.json are up ([f7dd52a](https://github.com/dvalfrid/rigstats/commit/f7dd52af214391e86700337f6a4ab504110e8b1b)), closes [#501](https://github.com/dvalfrid/rigstats/issues/501)
* **sensors:** say why the CPU values are empty when PawnIO is missing ([#523](https://github.com/dvalfrid/rigstats/issues/523)) ([e3bdd47](https://github.com/dvalfrid/rigstats/commit/e3bdd47e16f759de7669e0f42e034bfef72cad9c)), closes [#507](https://github.com/dvalfrid/rigstats/issues/507)
* **sensors:** stop counting sleep as a hardware worker hang ([#530](https://github.com/dvalfrid/rigstats/issues/530)) ([7db713e](https://github.com/dvalfrid/rigstats/commit/7db713e068d4b81db6f392aa4808d59800bad4de)), closes [#527](https://github.com/dvalfrid/rigstats/issues/527)
* **settings:** keep floating mode turned on over the desktop wallpaper ([#553](https://github.com/dvalfrid/rigstats/issues/553)) ([46f7f32](https://github.com/dvalfrid/rigstats/commit/46f7f32f99faba53c5f07c8280a84bd63fd537e1)), closes [#552](https://github.com/dvalfrid/rigstats/issues/552)
* **tray:** draw the Control Center icon as a whole dial ([#542](https://github.com/dvalfrid/rigstats/issues/542)) ([0806184](https://github.com/dvalfrid/rigstats/commit/0806184697e231283514d4a2e0b13625843750da)), closes [#541](https://github.com/dvalfrid/rigstats/issues/541)
* **wallpaper:** restart the host when a new desktop background destroys its window ([#565](https://github.com/dvalfrid/rigstats/issues/565)) ([8c91e29](https://github.com/dvalfrid/rigstats/commit/8c91e29bd7ca60963a40f967195209323192f7ea)), closes [#564](https://github.com/dvalfrid/rigstats/issues/564)


### Performance Improvements

* **app:** let the tray thread rest, and ping only for someone who looks ([#534](https://github.com/dvalfrid/rigstats/issues/534)) ([ff38cbe](https://github.com/dvalfrid/rigstats/commit/ff38cbea27f3f4dc0cdb0e4977f113f93f2e53ab)), closes [#468](https://github.com/dvalfrid/rigstats/issues/468)
* **app:** read the process list in one Windows call per tick ([#518](https://github.com/dvalfrid/rigstats/issues/518)) ([20ebb5f](https://github.com/dvalfrid/rigstats/commit/20ebb5fcdaeeb2cc7af31e62977ae019a446849f)), closes [#463](https://github.com/dvalfrid/rigstats/issues/463)
* **app:** read the process list without a thread pool, halving idle CPU ([#517](https://github.com/dvalfrid/rigstats/issues/517)) ([faa9421](https://github.com/dvalfrid/rigstats/commit/faa9421bcccaf539caa331cb54fb1a204294d502)), closes [#463](https://github.com/dvalfrid/rigstats/issues/463)
* **app:** two tokio workers, and a release profile with thin LTO ([#533](https://github.com/dvalfrid/rigstats/issues/533)) ([3768114](https://github.com/dvalfrid/rigstats/commit/3768114291d1daf02637481b961c2cc056d42e7a)), closes [#467](https://github.com/dvalfrid/rigstats/issues/467)
* **battery:** ask Windows whether there is a battery, WMI only when there is one ([#505](https://github.com/dvalfrid/rigstats/issues/505)) ([f407c92](https://github.com/dvalfrid/rigstats/commit/f407c92df9426cf244dec9dd39cb34eea393d223)), closes [#473](https://github.com/dvalfrid/rigstats/issues/473)
* **battery:** ask WMI about the battery once a minute on a PC without one ([#471](https://github.com/dvalfrid/rigstats/issues/471)) ([9af3ff4](https://github.com/dvalfrid/rigstats/commit/9af3ff41ea43d3784b2ac6aa1d6b695cb96403ae)), closes [#464](https://github.com/dvalfrid/rigstats/issues/464)
* **recording:** parse the sessions index only when it changed ([#532](https://github.com/dvalfrid/rigstats/issues/532)) ([7bd3673](https://github.com/dvalfrid/rigstats/commit/7bd36731d9f6f7b036dd46b42f7ae3298737ec99))
* **tools:** measure what RIGStats costs the PC and record a baseline ([#516](https://github.com/dvalfrid/rigstats/issues/516)) ([1829274](https://github.com/dvalfrid/rigstats/commit/18292745b273bd6768dd85fd5844a7aee369948c))

## [1.50.0](https://github.com/dvalfrid/rigstats/compare/v1.49.1...v1.50.0) (2026-10-19)


### Features

* **control:** a compact Overview with a Mouse tile, sidebar fits ([#441](https://github.com/dvalfrid/rigstats/issues/441)) ([ba5fb8f](https://github.com/dvalfrid/rigstats/commit/ba5fb8f478b59990960e4726c8dee45d35da4bfc)), closes [#440](https://github.com/dvalfrid/rigstats/issues/440)
* **control:** a sleeping keyboard, mouse or headset gets the profile when it wakes ([#490](https://github.com/dvalfrid/rigstats/issues/490)) ([1fefe67](https://github.com/dvalfrid/rigstats/commit/1fefe676469056a1e9655a3cad844686a50ba900))
* **control:** live beside Armoury Crate — fans yield to its fan service ([#422](https://github.com/dvalfrid/rigstats/issues/422)) ([91f9a4e](https://github.com/dvalfrid/rigstats/commit/91f9a4e4837f1a83d9514566fd3a27113f805819))
* **diagnostics:** log mouse and headset reads with their raw replies ([#439](https://github.com/dvalfrid/rigstats/issues/439)) ([122a8fe](https://github.com/dvalfrid/rigstats/commit/122a8feac8b55cd1a636e3e9d3bc8fe7cb3cab73))
* **headset:** sidetone and noise reduction on a Headset page ([#430](https://github.com/dvalfrid/rigstats/issues/430)) ([ad66824](https://github.com/dvalfrid/rigstats/commit/ad66824301c1c473656a7655516a493899f8745c)), closes [#428](https://github.com/dvalfrid/rigstats/issues/428)
* **headset:** the equalizer on the Headset page, and a preset per profile ([#487](https://github.com/dvalfrid/rigstats/issues/487)) ([82e4ca4](https://github.com/dvalfrid/rigstats/commit/82e4ca4c98df5a2f04224d21760b3ad5c6775797))
* **hotkeys:** Ctrl+Alt+F1-F9 switch straight to a profile ([#470](https://github.com/dvalfrid/rigstats/issues/470)) ([ac409d6](https://github.com/dvalfrid/rigstats/commit/ac409d6d23a8ba9784910bf4aa502db253a36327)), closes [#456](https://github.com/dvalfrid/rigstats/issues/456)
* **keyboard:** Fn + a number on the keyboard switches the profile ([#475](https://github.com/dvalfrid/rigstats/issues/475)) ([cb6d362](https://github.com/dvalfrid/rigstats/commit/cb6d3624a535beabeeb0e08da1e9fff302932f9a)), closes [#459](https://github.com/dvalfrid/rigstats/issues/459)
* **keyboard:** sleep, power saving and the low-battery level, kept in the keyboard ([#477](https://github.com/dvalfrid/rigstats/issues/477)) ([11a8283](https://github.com/dvalfrid/rigstats/commit/11a828322de6a552cd887a56d5315693fdc16a8a)), closes [#460](https://github.com/dvalfrid/rigstats/issues/460)
* **keyboard:** the keyboard's onboard profile per Control Center profile ([#472](https://github.com/dvalfrid/rigstats/issues/472)) ([9680479](https://github.com/dvalfrid/rigstats/commit/9680479c73b8ccb422b20ca874ead906e7086529)), closes [#458](https://github.com/dvalfrid/rigstats/issues/458)
* **microphone:** level slider and a live level meter ([#429](https://github.com/dvalfrid/rigstats/issues/429)) ([bb85815](https://github.com/dvalfrid/rigstats/commit/bb8581509ad70905fdfe828124ca183f85da60fe)), closes [#427](https://github.com/dvalfrid/rigstats/issues/427)
* **microphone:** mute the microphone from the tray and Ctrl+Alt+M ([#426](https://github.com/dvalfrid/rigstats/issues/426)) ([985b092](https://github.com/dvalfrid/rigstats/commit/985b092b4696140ace8e15e115879d3d4d89ff1a))
* **mouse:** a drawing of the mouse that shows which button is which ([#437](https://github.com/dvalfrid/rigstats/issues/437)) ([27ff1a0](https://github.com/dvalfrid/rigstats/commit/27ff1a06c1409098e12d383aee140676cb182465))
* **mouse:** rebind ROG mouse buttons per onboard profile ([#436](https://github.com/dvalfrid/rigstats/issues/436)) ([3674aac](https://github.com/dvalfrid/rigstats/commit/3674aac334ab5302309eded958fe5d97cfce96c8)), closes [#433](https://github.com/dvalfrid/rigstats/issues/433)
* **mouse:** ROG mouse settings and an onboard profile per Control Center profile ([#434](https://github.com/dvalfrid/rigstats/issues/434)) ([32198c7](https://github.com/dvalfrid/rigstats/commit/32198c7bb9cda161a1de9780d4238101197ad54d))
* **mouse:** settings for the older ROG mouse families ([#454](https://github.com/dvalfrid/rigstats/issues/454)) ([e94e8dc](https://github.com/dvalfrid/rigstats/commit/e94e8dc6984261f31bf6c0cb6f2541ef36611907))
* **notifications:** say so when Windows has turned RIGStats' notifications off ([#450](https://github.com/dvalfrid/rigstats/issues/450)) ([c275c2d](https://github.com/dvalfrid/rigstats/commit/c275c2dc572791dbe4a7f993fc91ee93febd475d))
* **website:** the supported-device lists as tabs with a search field ([#494](https://github.com/dvalfrid/rigstats/issues/494)) ([e57074d](https://github.com/dvalfrid/rigstats/commit/e57074dd63c2f16ae2ff386833eb82b4fe0bd90e))


### Bug Fixes

* **alerts:** no low-battery alert while the laptop is charging ([#424](https://github.com/dvalfrid/rigstats/issues/424)) ([0a6ea9f](https://github.com/dvalfrid/rigstats/commit/0a6ea9fd8a085bc88debbce3f83277b95e1cf33c)), closes [#340](https://github.com/dvalfrid/rigstats/issues/340)
* **control:** draw the error's dismiss button as an icon, not a missing glyph ([#480](https://github.com/dvalfrid/rigstats/issues/480)) ([fd832e6](https://github.com/dvalfrid/rigstats/commit/fd832e639aae0b2e3b97f63575fd341d2b6a8125)), closes [#479](https://github.com/dvalfrid/rigstats/issues/479)
* **control:** several mice and keyboards - every device switches, every mouse found once ([#486](https://github.com/dvalfrid/rigstats/issues/486)) ([0f5b25e](https://github.com/dvalfrid/rigstats/commit/0f5b25e3a72b009eda75393af4b9c5c14b3666c8)), closes [#484](https://github.com/dvalfrid/rigstats/issues/484)
* **control:** switch the onboard profiles before writing the lighting ([#492](https://github.com/dvalfrid/rigstats/issues/492)) ([73d3b83](https://github.com/dvalfrid/rigstats/commit/73d3b83b75e362b7688a57827f6a821205894b49)), closes [#491](https://github.com/dvalfrid/rigstats/issues/491)
* **control:** two Omni receivers — each one's mouse and keyboard found, one device per tab ([#488](https://github.com/dvalfrid/rigstats/issues/488)) ([64f92d8](https://github.com/dvalfrid/rigstats/commit/64f92d86029718afd5557cc10eb62056394db260))
* **keyboard:** follow the keyboard by cable too — vendor collections only, under a lock ([#478](https://github.com/dvalfrid/rigstats/issues/478)) ([017d762](https://github.com/dvalfrid/rigstats/commit/017d762074a90ca7a087b4dc6ae2671f9e3c58b6))
* **keyboard:** keep the chosen sleep time and power saving across the keyboard's profile switches ([#498](https://github.com/dvalfrid/rigstats/issues/498)) ([8471b18](https://github.com/dvalfrid/rigstats/commit/8471b1804711b42988c0ba0d5277da8b4802cde4))
* **keyboard:** mark the Falchion Ace HFX's profiles verified ([#493](https://github.com/dvalfrid/rigstats/issues/493)) ([01a6108](https://github.com/dvalfrid/rigstats/commit/01a610890922e30f7c99b5c348d5b2a5e8dbbc12))
* **mouse:** show ASUS's own product names ([#453](https://github.com/dvalfrid/rigstats/issues/453)) ([71ae178](https://github.com/dvalfrid/rigstats/commit/71ae1783ab01bbde0fa1f558293ce2b71b15d297))
* **mouse:** take a reply only when it repeats the whole question ([#443](https://github.com/dvalfrid/rigstats/issues/443)) ([3b34fa6](https://github.com/dvalfrid/rigstats/commit/3b34fa6b212b8e8f536c7b56b8ea1b195dc67b87))
* **notifications:** send notifications as RIGStats, not Windows PowerShell ([#448](https://github.com/dvalfrid/rigstats/issues/448)) ([c10410f](https://github.com/dvalfrid/rigstats/commit/c10410f0fa3f1c8989082c3adec886fcfb8027ea)), closes [#447](https://github.com/dvalfrid/rigstats/issues/447)
* **website:** links within the page land on their section, not short of it ([#499](https://github.com/dvalfrid/rigstats/issues/499)) ([9429571](https://github.com/dvalfrid/rigstats/commit/9429571d5a26c29b0fbd391926160282311f58ac))


### Performance Improvements

* **control:** answer a profile switch before the lighting and wireless devices ([#496](https://github.com/dvalfrid/rigstats/issues/496)) ([a342e22](https://github.com/dvalfrid/rigstats/commit/a342e22c3bf2ee3e6ea6a87a16c8897be6569dec))

## [1.49.1](https://github.com/dvalfrid/rigstats/compare/v1.49.0...v1.49.1) (2026-10-17)


### Bug Fixes

* **deps:** upgrade zip to 9 — three new advisories stopped the release build ([#419](https://github.com/dvalfrid/rigstats/issues/419)) ([72263bb](https://github.com/dvalfrid/rigstats/commit/72263bb28a4a33ad5725182dafbe61cfbb43950c))

## [1.49.0](https://github.com/dvalfrid/rigstats/compare/v1.48.1...v1.49.0) (2026-10-16)


### Features

* **control:** log what is handed back to the firmware, and why ([#386](https://github.com/dvalfrid/rigstats/issues/386)) ([9dce146](https://github.com/dvalfrid/rigstats/commit/9dce1467d56fb6a610d5139af918484f34b70c20)), closes [#385](https://github.com/dvalfrid/rigstats/issues/385)
* **peripherals:** battery of Logitech devices behind a Bolt or Unifying receiver ([#408](https://github.com/dvalfrid/rigstats/issues/408)) ([17f9236](https://github.com/dvalfrid/rigstats/commit/17f9236129a43e78a537428758354e5d1e651d67))
* **problems:** every problem reported one way ([#377](https://github.com/dvalfrid/rigstats/issues/377)) ([57d5787](https://github.com/dvalfrid/rigstats/commit/57d5787035964c6321cc2b22a7c973654afb2acf))
* **sidecar:** leave out hardware that keeps crashing the sensor reader, and say so ([#389](https://github.com/dvalfrid/rigstats/issues/389)) ([d0d7698](https://github.com/dvalfrid/rigstats/commit/d0d769802c3383bab0988c6d9151cbab5ac555c8))
* **sidecar:** run LibreHardwareMonitor in a worker process the service restarts ([#388](https://github.com/dvalfrid/rigstats/issues/388)) ([f8654e3](https://github.com/dvalfrid/rigstats/commit/f8654e3430f7d0d4c758308fbaf8ae5d4a7e604f))


### Bug Fixes

* **control:** don't make a risky SMU write when the boot-crash marker can't be written ([#391](https://github.com/dvalfrid/rigstats/issues/391)) ([33de361](https://github.com/dvalfrid/rigstats/commit/33de36100742adcd9050f192363edb8c6ee390b8)), closes [#390](https://github.com/dvalfrid/rigstats/issues/390)
* **peripherals:** show a disconnected Bluetooth headset as not connected ([#412](https://github.com/dvalfrid/rigstats/issues/412)) ([558fecb](https://github.com/dvalfrid/rigstats/commit/558fecb1b555d1256c212318aae68219d89c76cf)), closes [#411](https://github.com/dvalfrid/rigstats/issues/411)
* **sidecar:** one client or one failure can no longer take the whole service down ([#379](https://github.com/dvalfrid/rigstats/issues/379)) ([f6d1e3b](https://github.com/dvalfrid/rigstats/commit/f6d1e3b0fc2efea870743c03586e0e9838189dc9)), closes [#378](https://github.com/dvalfrid/rigstats/issues/378)
* **sidecar:** open the hardware after the service has started, not before ([#384](https://github.com/dvalfrid/rigstats/issues/384)) ([b0cee04](https://github.com/dvalfrid/rigstats/commit/b0cee040dc56441ac05cc6af5b5581978b5c56b6)), closes [#383](https://github.com/dvalfrid/rigstats/issues/383)
* **tray:** no empty tooltip box over the tray hover card ([#362](https://github.com/dvalfrid/rigstats/issues/362)) ([bffaf97](https://github.com/dvalfrid/rigstats/commit/bffaf970d24b3931865e3c38ac405fcfd232d8e0)), closes [#359](https://github.com/dvalfrid/rigstats/issues/359)
* **tray:** only find RigStats' own windows, not other programs' ([#367](https://github.com/dvalfrid/rigstats/issues/367)) ([1e94c83](https://github.com/dvalfrid/rigstats/commit/1e94c836f01d1bc46a636775b74cef0a1e4aa0dd)), closes [#366](https://github.com/dvalfrid/rigstats/issues/366)
* **tray:** show the hover card again after the menu closes ([#361](https://github.com/dvalfrid/rigstats/issues/361)) ([bee0d0e](https://github.com/dvalfrid/rigstats/commit/bee0d0ede65f3987345d6bdf151ffb098fdb1523))

## [1.48.1](https://github.com/dvalfrid/rigstats/compare/v1.48.0...v1.48.1) (2026-10-15)


### Bug Fixes

* **control:** a crashing graphics driver can't take the service down ([#372](https://github.com/dvalfrid/rigstats/issues/372)) ([baf9005](https://github.com/dvalfrid/rigstats/commit/baf90059ea30504e925b1122cb9edbe155205d45))

## [1.48.0](https://github.com/dvalfrid/rigstats/compare/v1.47.0...v1.48.0) (2026-10-14)


### Features

* **peripherals:** show a disconnected device as not connected at once ([#352](https://github.com/dvalfrid/rigstats/issues/352)) ([e968532](https://github.com/dvalfrid/rigstats/commit/e9685328419733bf1f81abdb826abbb748bc1fc8))
* **peripherals:** show charging of Logitech devices on Bluetooth ([#350](https://github.com/dvalfrid/rigstats/issues/350)) ([94e5dfb](https://github.com/dvalfrid/rigstats/commit/94e5dfb402024b58589e8e786d2a84c3c75b6bd3))
* **peripherals:** show the battery of Bluetooth devices ([#348](https://github.com/dvalfrid/rigstats/issues/348)) ([193f659](https://github.com/dvalfrid/rigstats/commit/193f659e93a87398b8d9277badf16461db5f4b48))
* **updates:** release highlights in the Updates window and on GitHub ([#325](https://github.com/dvalfrid/rigstats/issues/325)) ([5dd0090](https://github.com/dvalfrid/rigstats/commit/5dd00904536a032402e03a21e6ec0d3e11672b69)), closes [#324](https://github.com/dvalfrid/rigstats/issues/324)


### Bug Fixes

* **deps:** bump rustls to 0.23.46 for RUSTSEC-2026-0346..0349 ([#358](https://github.com/dvalfrid/rigstats/issues/358)) ([ff02a12](https://github.com/dvalfrid/rigstats/commit/ff02a123ad7d29680d951f5310946bccc9399516)), closes [#357](https://github.com/dvalfrid/rigstats/issues/357)
* **gpu:** keep the app off the dGPU so Eco-mode switches don't kill it ([#339](https://github.com/dvalfrid/rigstats/issues/339)) ([e6d80c0](https://github.com/dvalfrid/rigstats/commit/e6d80c0b9936cc48908ddd9bef29df110a9faab2))
* **release:** strip issue links from the PAD file's change info ([#356](https://github.com/dvalfrid/rigstats/issues/356)) ([e7ca71e](https://github.com/dvalfrid/rigstats/commit/e7ca71ef26865b620f62b1badc14d7b324940dde)), closes [#355](https://github.com/dvalfrid/rigstats/issues/355)

## [1.47.0](https://github.com/dvalfrid/rigstats/compare/v1.46.0...v1.47.0) (2026-10-11)


### Features

* **profiles:** desktop background picture per profile ([#316](https://github.com/dvalfrid/rigstats/issues/316)) ([c526451](https://github.com/dvalfrid/rigstats/commit/c52645128adbb17a963a98809685afce6e880f85))
* **profiles:** switch profile automatically while a program runs ([#315](https://github.com/dvalfrid/rigstats/issues/315)) ([c650d09](https://github.com/dvalfrid/rigstats/commit/c650d09875252714cee2c35be04e5cb538c592c9))
* **profiles:** Wallpaper Engine per profile ([#319](https://github.com/dvalfrid/rigstats/issues/319)) ([5552067](https://github.com/dvalfrid/rigstats/commit/5552067122c3527de38a5ea3b9e066f088351f56))


### Bug Fixes

* **profiles:** a program started after a hand pick still switches ([#318](https://github.com/dvalfrid/rigstats/issues/318)) ([5b84ee9](https://github.com/dvalfrid/rigstats/commit/5b84ee9bdb228deb747835612d69b2c5aee00982)), closes [#317](https://github.com/dvalfrid/rigstats/issues/317)
* **status:** name the dependency versions that are actually built in ([#313](https://github.com/dvalfrid/rigstats/issues/313)) ([d959f5b](https://github.com/dvalfrid/rigstats/commit/d959f5ba3d1cb54f7b5ad857600754fc7d436323))

## [1.46.0](https://github.com/dvalfrid/rigstats/compare/v1.45.1...v1.46.0) (2026-10-10)


### Features

* **control:** give every profile its own dashboard look and rebuild Settings and the Control Center ([#309](https://github.com/dvalfrid/rigstats/issues/309)) ([1fd382f](https://github.com/dvalfrid/rigstats/commit/1fd382f610b86a928ce02a106f31c26d8563b398))
* **control:** row-style CPU, Graphics card and Lighting pages; new screenshots ([573c7d4](https://github.com/dvalfrid/rigstats/commit/573c7d4f639e177f4e52d0135ca1d29c87b77219))
* **control:** show battery and connection for wireless devices and in the tray card ([29e24e3](https://github.com/dvalfrid/rigstats/commit/29e24e3eb707e2fcf2d89940fafa24e498e112a4))
* **ui:** move About, Status, Updates and Session History onto ui_kit ([#311](https://github.com/dvalfrid/rigstats/issues/311)) ([6f1bff7](https://github.com/dvalfrid/rigstats/commit/6f1bff7310666a8be0b5cdeff70d47ead4268643))


### Bug Fixes

* **wallpaper:** show the active Control Center profile in desktop wallpaper mode ([#304](https://github.com/dvalfrid/rigstats/issues/304)) ([57b2316](https://github.com/dvalfrid/rigstats/commit/57b2316b52f66407ea5faff8c135b4d0d2ffeb83)), closes [#302](https://github.com/dvalfrid/rigstats/issues/302)

## [1.45.1](https://github.com/dvalfrid/rigstats/compare/v1.45.0...v1.45.1) (2026-10-09)


### Bug Fixes

* **wallpaper:** tray hover card and alerts keep updating in desktop wallpaper mode ([#300](https://github.com/dvalfrid/rigstats/issues/300)) ([f104ba6](https://github.com/dvalfrid/rigstats/commit/f104ba62b4f63aa2a6385bc568b2cf711e1ee1b8))

## [1.45.0](https://github.com/dvalfrid/rigstats/compare/v1.44.0...v1.45.0) (2026-10-09)


### Features

* **lighting:** name the keyboard behind the ROG Omni receiver ([#285](https://github.com/dvalfrid/rigstats/issues/285)) ([a68e391](https://github.com/dvalfrid/rigstats/commit/a68e39150919fbdca5b3d358884aa45c8212b1f1))
* **peripherals:** Peripherals panel, tray hover card and low-battery alerts ([#295](https://github.com/dvalfrid/rigstats/issues/295)) ([8786ffa](https://github.com/dvalfrid/rigstats/commit/8786ffa876bfa4c6f9bf5ad302b300e05bbcc01a))
* **peripherals:** read the battery of ROG wireless devices into the telemetry ([#294](https://github.com/dvalfrid/rigstats/issues/294)) ([fb650c2](https://github.com/dvalfrid/rigstats/commit/fb650c2e222629549de683897373ecebcb01a79b))
* **sidecar:** keep crash dumps of the sensor service for administrators ([cc24bdc](https://github.com/dvalfrid/rigstats/commit/cc24bdc24e20c8936b6eec0c866538155db3f67c)), closes [#220](https://github.com/dvalfrid/rigstats/issues/220)


### Bug Fixes

* **ci:** read only the package version when naming the test installer ([#298](https://github.com/dvalfrid/rigstats/issues/298)) ([da9a8b3](https://github.com/dvalfrid/rigstats/commit/da9a8b318905cbd6cfdcac5ed0fb0ef301af40cb))
* **ci:** submit to winget after each release unless the release PR is held ([ab5d3f7](https://github.com/dvalfrid/rigstats/commit/ab5d3f7694479787c7b545485916b83aad9aca79)), closes [#246](https://github.com/dvalfrid/rigstats/issues/246)
* **deps:** update crates with security advisories ([1808035](https://github.com/dvalfrid/rigstats/commit/180803521ce0fbbd4b89fda451185f501cb58078)), closes [#224](https://github.com/dvalfrid/rigstats/issues/224)
* **installer:** quote the service path and always install under Program Files ([#277](https://github.com/dvalfrid/rigstats/issues/277)) ([8383a41](https://github.com/dvalfrid/rigstats/commit/8383a41800c3e16ea51c6680c198900644bf4ed2))
* **lighting:** find the keyboard on the ROG Omni receiver again ([#281](https://github.com/dvalfrid/rigstats/issues/281)) ([99127fa](https://github.com/dvalfrid/rigstats/commit/99127fab9e0dabcb67f1f851d958b540608e3ba3)), closes [#280](https://github.com/dvalfrid/rigstats/issues/280)
* **lighting:** match the ROG Delta II's replies to the command they answer ([#283](https://github.com/dvalfrid/rigstats/issues/283)) ([8b7f06a](https://github.com/dvalfrid/rigstats/commit/8b7f06ab5b083d71a1d3a6683dbc55ddc1b11581)), closes [#282](https://github.com/dvalfrid/rigstats/issues/282)
* **sidecar:** upgrade LibreHardwareMonitor to 0.9.7-pre749 for the NVML crash fix ([#256](https://github.com/dvalfrid/rigstats/issues/256)) ([6afac4d](https://github.com/dvalfrid/rigstats/commit/6afac4d196582b724c23b79bac77ff2990303d2b))
* **tray:** keep the profile submenu in step with added, renamed and deleted profiles ([#258](https://github.com/dvalfrid/rigstats/issues/258)) ([a55bed3](https://github.com/dvalfrid/rigstats/commit/a55bed30765e894f6c24433e46f11305f8467a02)), closes [#257](https://github.com/dvalfrid/rigstats/issues/257)

## [1.44.0](https://github.com/dvalfrid/rigstats/compare/v1.43.0...v1.44.0) (2026-10-07)


### Features

* **control:** NVIDIA desktop GPU power limit through NVML ([eb9ce05](https://github.com/dvalfrid/rigstats/commit/eb9ce05794ce3d00c13db28ae4b5d70a63c0e26f)), closes [#210](https://github.com/dvalfrid/rigstats/issues/210)
* **gpu:** show VRAM temperature in the GPU panel and the overlay ([732b890](https://github.com/dvalfrid/rigstats/commit/732b89016723670ff851cc70b62cf678f83385d7))
* **lighting:** add ASUS keyboards and headsets from Gear Link's device data ([2034866](https://github.com/dvalfrid/rigstats/commit/20348667a0a9a675e1115fc8fb119e6d0bf6941d)), closes [#240](https://github.com/dvalfrid/rigstats/issues/240)
* **lighting:** name every ROG mouse on the Omni receiver and offer the WDL switch ([8654a92](https://github.com/dvalfrid/rigstats/commit/8654a92710e9bbc09e1bb8ec78c5bcab0ac79a9b)), closes [#238](https://github.com/dvalfrid/rigstats/issues/238)
* **lighting:** name the Omni receiver's mouse and switch its lighting mode ([66dcdae](https://github.com/dvalfrid/rigstats/commit/66dcdae145a0e46c7d698b90cd6cce7b4553d3cb)), closes [#236](https://github.com/dvalfrid/rigstats/issues/236)
* **lighting:** probe ASUS receivers in diagnostics and add a device report form ([430b476](https://github.com/dvalfrid/rigstats/commit/430b476b3e6e75e87a9e9d7e93cad4065399ff15)), closes [#239](https://github.com/dvalfrid/rigstats/issues/239)
* **overlay:** align values in columns with dividers and configurable column count ([3329b0a](https://github.com/dvalfrid/rigstats/commit/3329b0a55ae084bdf861df3d728f509c213829c0)), closes [#235](https://github.com/dvalfrid/rigstats/issues/235)


### Bug Fixes

* **control:** keep an unavailable GPU driver from blocking profiles ([cbc4ac8](https://github.com/dvalfrid/rigstats/commit/cbc4ac8b80982ab5b2be00afa18c05039075d179)), closes [#241](https://github.com/dvalfrid/rigstats/issues/241)
* **control:** log a refused Control Center client once, not on every retry ([ea99ea0](https://github.com/dvalfrid/rigstats/commit/ea99ea05e6ebd7fffbea49b21ddcfdf9a45bfd3c)), closes [#231](https://github.com/dvalfrid/rigstats/issues/231)
* **control:** recover from an unreadable profiles.json instead of locking the Control Center ([1ecd7dc](https://github.com/dvalfrid/rigstats/commit/1ecd7dcf2a4a3f669763977fccf9717b7be896bd)), closes [#221](https://github.com/dvalfrid/rigstats/issues/221)
* **control:** restart the service when the fan curve loop hangs ([0209d5b](https://github.com/dvalfrid/rigstats/commit/0209d5b0079acba652da9aabfaf691939add9cfb)), closes [#222](https://github.com/dvalfrid/rigstats/issues/222)
* **lighting:** name LampArray devices clearly and explain the ASUS lighting toggle ([95aabc2](https://github.com/dvalfrid/rigstats/commit/95aabc26399b6eb91cb1b24a01cbe7d0fb39ea7a)), closes [#237](https://github.com/dvalfrid/rigstats/issues/237)
* **sensor:** drop telemetry clients that stop reading and allow more of them ([bb9f58f](https://github.com/dvalfrid/rigstats/commit/bb9f58f4f90c5309600dfc5fcf8634f5af4681ff)), closes [#232](https://github.com/dvalfrid/rigstats/issues/232)
* **sensor:** keep rigstats-sensor.log bounded while the service runs ([2ab6794](https://github.com/dvalfrid/rigstats/commit/2ab6794d2d387dcc441ff9d73dadc4b2825163bf)), closes [#223](https://github.com/dvalfrid/rigstats/issues/223)
* **sidecar:** log earlier crashes the service could not record itself ([059292f](https://github.com/dvalfrid/rigstats/commit/059292f41a0014b6a34214d5fd5b6ab764a794ac)), closes [#242](https://github.com/dvalfrid/rigstats/issues/242)

## [1.43.0](https://github.com/dvalfrid/rigstats/compare/v1.42.1...v1.43.0) (2026-10-04)


### Features

* **lighting:** drive philips hue rooms through the hue bridge ([bd47f6a](https://github.com/dvalfrid/rigstats/commit/bd47f6a6a6691ebe314737a08851d2a4353f306d)), closes [#215](https://github.com/dvalfrid/rigstats/issues/215)


### Bug Fixes

* **control:** fall back to an available power plan when the profile's plan is missing ([81bda8a](https://github.com/dvalfrid/rigstats/commit/81bda8af6eac9d44c219536654550d52c02efcb2)), closes [#217](https://github.com/dvalfrid/rigstats/issues/217)
* **control:** keep the service pipes between the app and the service ([cf99bbb](https://github.com/dvalfrid/rigstats/commit/cf99bbb03ecee10254dca86f2412ec54283ccefb)), closes [#229](https://github.com/dvalfrid/rigstats/issues/229)
* **control:** restrict the service data folder to the service ([e0f914c](https://github.com/dvalfrid/rigstats/commit/e0f914c7c20a7dce636fa693f53312441f3f21bd)), closes [#228](https://github.com/dvalfrid/rigstats/issues/228)
* **gpu:** end the ADLX session on stop and recover when the driver refuses a new one ([8f9b74e](https://github.com/dvalfrid/rigstats/commit/8f9b74eaaa54a6cf07e5be6f9d64b95372cc38f4)), closes [#230](https://github.com/dvalfrid/rigstats/issues/230)
* **stability:** log every crash and restart tasks that panic ([9953778](https://github.com/dvalfrid/rigstats/commit/9953778acf7aa6c4caadd494c3b3db37f2e05c48)), closes [#219](https://github.com/dvalfrid/rigstats/issues/219)
* **updater:** verify the downloaded installer before launching it ([b61b576](https://github.com/dvalfrid/rigstats/commit/b61b576397f9601bdc1cdf7a70b4f307aa4c9621)), closes [#227](https://github.com/dvalfrid/rigstats/issues/227)

## [1.42.1](https://github.com/dvalfrid/rigstats/compare/v1.42.0...v1.42.1) (2026-10-04)


### Bug Fixes

* **control:** read the app's signature so the Control Center connects ([ae510af](https://github.com/dvalfrid/rigstats/commit/ae510aff234798d2e63809c808d74caff93ea7a7))

## [1.42.0](https://github.com/dvalfrid/rigstats/compare/v1.41.0...v1.42.0) (2026-10-04)


### Features

* **control:** add fan control with per-header curves ([b9da6e6](https://github.com/dvalfrid/rigstats/commit/b9da6e66ccfa840000d1b9583a34474c050d6bfc)), closes [#188](https://github.com/dvalfrid/rigstats/issues/188)
* **control:** add the Control Center service-side foundation ([f2d7bd4](https://github.com/dvalfrid/rigstats/commit/f2d7bd44d9c9795bde884125bc2f96fd2ba66b0a))
* **control:** add the Rust control pipe client ([55e1ba1](https://github.com/dvalfrid/rigstats/commit/55e1ba1c380b83395ce215b8489f4576f5d62aa0))
* **control:** choose each profile's power plan and manage profiles ([4d8531e](https://github.com/dvalfrid/rigstats/commit/4d8531e6af7403e6ae9d72056bfd62b4ba0465e8)), closes [#211](https://github.com/dvalfrid/rigstats/issues/211)
* **control:** control the light bar's desk lamp, also from the tray ([1fe74fa](https://github.com/dvalfrid/rigstats/commit/1fe74fa4ee4d9b3b2d8058f882edf299388dfcfa)), closes [#214](https://github.com/dvalfrid/rigstats/issues/214)
* **control:** find a headset switched on after the service started ([ab3d239](https://github.com/dvalfrid/rigstats/commit/ab3d23999fa511edfb5ea39a17367556289231cd)), closes [#212](https://github.com/dvalfrid/rigstats/issues/212)
* **control:** find lighting devices plugged in or switched while running ([80d6977](https://github.com/dvalfrid/rigstats/commit/80d69776b062b2cffda2b53019ffb7bb9842be4b)), closes [#212](https://github.com/dvalfrid/rigstats/issues/212)
* **control:** light ASUS Aura monitors, the light bar and Dynamic Lighting devices ([83a0b43](https://github.com/dvalfrid/rigstats/commit/83a0b43f5f3e85c5353c2bbfdea52b87e5f8b13d)), closes [#212](https://github.com/dvalfrid/rigstats/issues/212)
* **control:** light ROG keyboards and the ROG Delta II with Aura Sync ([0d2033d](https://github.com/dvalfrid/rigstats/commit/0d2033d6b99ecc83db842a70278de650d4d91b72))
* **control:** light the ROG Azoth X by cable too ([8622b24](https://github.com/dvalfrid/rigstats/commit/8622b2489969e8aeca5ff5d03070830b66514226)), closes [#213](https://github.com/dvalfrid/rigstats/issues/213)
* **control:** light the ROG Falchion Ace HFX ([8288823](https://github.com/dvalfrid/rigstats/commit/8288823919a3ccc59d5e0d7edf829ed8493ef553)), closes [#212](https://github.com/dvalfrid/rigstats/issues/212)
* **control:** list the supported lighting devices on the website and in the docs ([2e9c9ca](https://github.com/dvalfrid/rigstats/commit/2e9c9caa7512360b858dc22696b1f0aea1d653b9)), closes [#212](https://github.com/dvalfrid/rigstats/issues/212)
* **control:** lower AMD CPU power limits per profile ([47da897](https://github.com/dvalfrid/rigstats/commit/47da8974f6766a32dc72787ed1b0b3ca694e18b6)), closes [#189](https://github.com/dvalfrid/rigstats/issues/189)
* **control:** open a fan's curve from the Motherboard panel ([c0d5972](https://github.com/dvalfrid/rigstats/commit/c0d59721aa3367169176660e91b878e79fefde12)), closes [#188](https://github.com/dvalfrid/rigstats/issues/188)
* **control:** quick-pick lighting colours ([865e50a](https://github.com/dvalfrid/rigstats/commit/865e50aa5ed8ae397ddaffc78440ab19e8a8e47c))
* **control:** set ASUS Aura lighting per profile with Aura Sync ([89017e9](https://github.com/dvalfrid/rigstats/commit/89017e97a9e0c63b2f62d4f32cc8d370ed0cf55b)), closes [#192](https://github.com/dvalfrid/rigstats/issues/192)
* **control:** set the AMD GPU power limit per profile ([b842108](https://github.com/dvalfrid/rigstats/commit/b842108e8cd1d22487b9fbbb1b7502065381cdb6)), closes [#190](https://github.com/dvalfrid/rigstats/issues/190)
* **control:** undervolt with AMD Curve Optimizer per profile ([d108dae](https://github.com/dvalfrid/rigstats/commit/d108daefaab9c1b2099650bba8d34f181f688cca)), closes [#191](https://github.com/dvalfrid/rigstats/issues/191)
* **control:** wire the Control Center into the egui UI ([0687935](https://github.com/dvalfrid/rigstats/commit/06879357ae06cb71c8554a11ea0bd865337acce8)), closes [#187](https://github.com/dvalfrid/rigstats/issues/187)
* **diagnostics:** record fan/power control outcomes and fan channel mapping ([3b3a337](https://github.com/dvalfrid/rigstats/commit/3b3a3378eba8884307da733e551f7b3bb63a43d5)), closes [#207](https://github.com/dvalfrid/rigstats/issues/207)
* **diagnostics:** record lighting devices and a HID scan in the export ([58d757d](https://github.com/dvalfrid/rigstats/commit/58d757deb4148c2af791b6a5cb26d70c8dccec13)), closes [#212](https://github.com/dvalfrid/rigstats/issues/212)
* **tray:** open the Control Center from the tray menu ([aff277f](https://github.com/dvalfrid/rigstats/commit/aff277fc8462d58dd2592f334f73f7a66f0634b4)), closes [#188](https://github.com/dvalfrid/rigstats/issues/188)


### Bug Fixes

* **control:** keep a late animation frame from overwriting the next lighting effect ([3955358](https://github.com/dvalfrid/rigstats/commit/3955358269320b3bb67515ed122ccfcf17bd0cb5)), closes [#212](https://github.com/dvalfrid/rigstats/issues/212)
* **control:** light the ROG Azoth at full brightness ([a6334b9](https://github.com/dvalfrid/rigstats/commit/a6334b914daebaa935d33b2e8c1306127c4c2caf)), closes [#212](https://github.com/dvalfrid/rigstats/issues/212)
* **control:** report the service's real version ([af3cc53](https://github.com/dvalfrid/rigstats/commit/af3cc539816434fb6854a72c5daae09a7ad971a5))
* **control:** show the active profile's power plan, not its name ([a79790c](https://github.com/dvalfrid/rigstats/commit/a79790c5befc93927a11ca6dd22d601b81051f84))
* **control:** stop a colour preview from switching off the desk lamp ([865e50a](https://github.com/dvalfrid/rigstats/commit/865e50aa5ed8ae397ddaffc78440ab19e8a8e47c)), closes [#212](https://github.com/dvalfrid/rigstats/issues/212)
* **installer:** install PawnIO with its official setup ([ae5a9e7](https://github.com/dvalfrid/rigstats/commit/ae5a9e76c7e179d8d25762e206347252858da595)), closes [#205](https://github.com/dvalfrid/rigstats/issues/205)
* **recording:** wait longer for the session index lock ([f5217f4](https://github.com/dvalfrid/rigstats/commit/f5217f4fa9aac4f5904533abbf363ae054128cc8))
* **release:** sign the app and the service before packaging them ([8d9fb60](https://github.com/dvalfrid/rigstats/commit/8d9fb60dbda3be6eaae9fd0eb0d853db768cf987))
* **sensor:** close the hardware only after telemetry clients are done ([56bf0bc](https://github.com/dvalfrid/rigstats/commit/56bf0bcf0d46ecbea6acea590b3ce387da0fb175)), closes [#204](https://github.com/dvalfrid/rigstats/issues/204)
* **settings:** show which settings tab is selected ([f85499b](https://github.com/dvalfrid/rigstats/commit/f85499b899d70a3dd18c6689fc8b448e8d55d248))
* **settings:** wrap the overlay description before its toggle ([3fbbc3c](https://github.com/dvalfrid/rigstats/commit/3fbbc3c694c7cfd31080dbc889a8c82472c17352))
* **status:** give the debug log room again ([af92cc7](https://github.com/dvalfrid/rigstats/commit/af92cc7b6fa7477d6c570497e52b66046467221c))
* **updater:** show changelog scopes as labels, not raw markdown ([2b69674](https://github.com/dvalfrid/rigstats/commit/2b696747b1f78af4cc1774a62e3828e2e872fb6b))


### Performance Improvements

* **control:** let the light bar and Aura monitors run their own effects ([016689e](https://github.com/dvalfrid/rigstats/commit/016689e24026f3c00f1377d65fad49ab8c74a592)), closes [#212](https://github.com/dvalfrid/rigstats/issues/212)

## [1.41.0](https://github.com/dvalfrid/rigstats/compare/v1.40.0...v1.41.0) (2026-09-29)


### Features

* **gpu:** select displayed GPU from tray menu and Settings ([417c8db](https://github.com/dvalfrid/rigstats/commit/417c8db5897a0205afde291745b84666307afa1f)), closes [#197](https://github.com/dvalfrid/rigstats/issues/197)


### Bug Fixes

* **dialogs:** remove white flash when opening and closing dialogs ([42d81ba](https://github.com/dvalfrid/rigstats/commit/42d81ba81d9b9e92ea6fcb73fa5b2da9b78ccbe0)), closes [#203](https://github.com/dvalfrid/rigstats/issues/203)
* **dialogs:** restore minimized dialogs when reopened from tray ([4acb04d](https://github.com/dvalfrid/rigstats/commit/4acb04d4a9fe7b24857db5e3b2a60819c8c75893))
* **hardware:** query real Win32 classes in typed WMI queries ([e5db3df](https://github.com/dvalfrid/rigstats/commit/e5db3df6f61bc335245b88ccfed3f1016e4b8162)), closes [#198](https://github.com/dvalfrid/rigstats/issues/198)
* **overlay:** make the font-atlas self-heal actually run ([ee601b7](https://github.com/dvalfrid/rigstats/commit/ee601b7baa90e0a177d81f46bad8919458c40175)), closes [#199](https://github.com/dvalfrid/rigstats/issues/199)
* **overlay:** rebuild font atlas to recover lost glyph uploads ([d6fb3ff](https://github.com/dvalfrid/rigstats/commit/d6fb3ff0992774f04ad57b67c2bc47cf8bd28821)), closes [#199](https://github.com/dvalfrid/rigstats/issues/199)
* **overlay:** reset click-through guard on re-activation ([c77b1b7](https://github.com/dvalfrid/rigstats/commit/c77b1b7373cf4fc70d12ad993b1ec6f20e9d973a)), closes [#194](https://github.com/dvalfrid/rigstats/issues/194)
* **overlay:** show live values while in wallpaper mode ([3a6d9a0](https://github.com/dvalfrid/rigstats/commit/3a6d9a0c2085dc06e8fd65cbee34027f7b220a0b)), closes [#196](https://github.com/dvalfrid/rigstats/issues/196)


### Performance Improvements

* **startup:** replace remaining PowerShell detections with WMI ([6699f8c](https://github.com/dvalfrid/rigstats/commit/6699f8c2fa99e776a3b43111bce7610780b03dbb)), closes [#201](https://github.com/dvalfrid/rigstats/issues/201)

## [1.40.0](https://github.com/dvalfrid/rigstats/compare/v1.39.0...v1.40.0) (2026-09-28)


### Features

* **overlay:** add compact click-through game-overlay mode ([d736aad](https://github.com/dvalfrid/rigstats/commit/d736aad58bb5d37e59b700d0ca6c81f332d8366b)), closes [#183](https://github.com/dvalfrid/rigstats/issues/183)
* **overlay:** reorder overlay metrics and color them consistently with Alerts ([a3208ef](https://github.com/dvalfrid/rigstats/commit/a3208ef48608479b1e693b25124430d47c8a6d43)), closes [#186](https://github.com/dvalfrid/rigstats/issues/186)


### Bug Fixes

* **floating:** add real per-pixel DComp transparency instead of dimming text too ([8bd82fc](https://github.com/dvalfrid/rigstats/commit/8bd82fc6d835a9103b474cb23337769493611a67)), closes [#169](https://github.com/dvalfrid/rigstats/issues/169)
* **gpu:** refresh the GPU adapter LUID map periodically, not just when empty ([347b266](https://github.com/dvalfrid/rigstats/commit/347b266dbe892db9be2cdca5e02590ce54e081d8))
* **overlay:** only re-hide the window on the first resize, not every Scale change ([e6d56a0](https://github.com/dvalfrid/rigstats/commit/e6d56a0ff18cd0152323459e957d95160f353515))
* **tray:** recording blink no longer freezes after the tray menu closes ([94c2587](https://github.com/dvalfrid/rigstats/commit/94c2587e0bf2b1bdbaade73ee1b6dfd28c6c0cd2)), closes [#177](https://github.com/dvalfrid/rigstats/issues/177)

## [1.39.0](https://github.com/dvalfrid/rigstats/compare/v1.38.0...v1.39.0) (2026-09-11)


### Features

* **gpu:** add per-process GPU engine panel (GPU Apps) ([a85d2ca](https://github.com/dvalfrid/rigstats/commit/a85d2cab79f708f215e160567f26d1691e4fdeb8)), closes [#182](https://github.com/dvalfrid/rigstats/issues/182)
* **gpu:** collect GPU Engine diagnostics + build a regression fixture corpus ([92cd7b0](https://github.com/dvalfrid/rigstats/commit/92cd7b01739f276f38b4132348edc53236bc364a)), closes [#184](https://github.com/dvalfrid/rigstats/issues/184)
* **gpu:** show engine type alongside GPU in GPU Apps rows ([b8ff551](https://github.com/dvalfrid/rigstats/commit/b8ff551f63fe7741ab1ccdf3c6eb46c53bacc36f))


### Bug Fixes

* **ci:** dispatch the Release workflow against main, not the release tag ([35bca25](https://github.com/dvalfrid/rigstats/commit/35bca2556123936be8665bce319871bcab4ec0c3))
* **ci:** stop Release Please workflow failing after Cargo.lock sync ([f8690cc](https://github.com/dvalfrid/rigstats/commit/f8690cc1427172c561d89bf1ccad7297889caacf))
* **gpu:** left-align the GPU/engine column in GPU Apps ([8c7ed89](https://github.com/dvalfrid/rigstats/commit/8c7ed898f66ef93f19749aafb3aed4e4320e41c2))
* **gpu:** strip space-delimited GPU engine queue ordinals ([8e6de7a](https://github.com/dvalfrid/rigstats/commit/8e6de7a0bd500556be95ba53ad1734d3d1c0af86))

## [1.38.0](https://github.com/dvalfrid/rigstats/compare/v1.37.0...v1.38.0) (2026-09-05)


### Features

* **history:** add session recording and history viewer ([429f1b8](https://github.com/dvalfrid/rigstats/commit/429f1b8d6be4d766e8fba7b59bc4ca8b9639b701)), closes [#175](https://github.com/dvalfrid/rigstats/issues/175)
* **history:** put synced chart values on their own curves ([522a139](https://github.com/dvalfrid/rigstats/commit/522a139e67f079539114c7f711451125845230d4)), closes [#175](https://github.com/dvalfrid/rigstats/issues/175)
* **history:** whole-row click target and synced multi-chart hover values ([d78b45f](https://github.com/dvalfrid/rigstats/commit/d78b45f7448c8a3c7cc4c261affa6a6c6851e7df)), closes [#175](https://github.com/dvalfrid/rigstats/issues/175)
* **startup:** prevent launching a second RIGStats instance ([f4c9d2b](https://github.com/dvalfrid/rigstats/commit/f4c9d2b407697b14d5ed108bf4fe76062ec6ad52)), closes [#180](https://github.com/dvalfrid/rigstats/issues/180)
* **tray:** add procedurally-drawn icons to the tray menu rows ([26cae81](https://github.com/dvalfrid/rigstats/commit/26cae81fb8dd7117f91a461c46b9ce44012f64e9)), closes [#178](https://github.com/dvalfrid/rigstats/issues/178)
* **tray:** blink the recording indicator instead of a static dot ([9362390](https://github.com/dvalfrid/rigstats/commit/9362390246f6a3fb5e4e0767967631f4f515d9fb)), closes [#175](https://github.com/dvalfrid/rigstats/issues/175)


### Bug Fixes

* **alerts:** fire threshold notifications automatically ([650229c](https://github.com/dvalfrid/rigstats/commit/650229c7f4e1adc85dd50023c0aad6acd04646df)), closes [#179](https://github.com/dvalfrid/rigstats/issues/179)
* **ci:** add manual trigger to winget-submit as fallback for tag-ref reruns ([999ecc2](https://github.com/dvalfrid/rigstats/commit/999ecc2ba9e37089e2fb412d05abb070f706b429))
* **gpu:** guard against fatal wgpu device errors instead of panicking ([47091fb](https://github.com/dvalfrid/rigstats/commit/47091fb090bcfb2d384bc8838d3ad5f71acc8aac)), closes [#176](https://github.com/dvalfrid/rigstats/issues/176)
* **history:** harden session index against corruption and cross-process races ([3ee9186](https://github.com/dvalfrid/rigstats/commit/3ee91868c0e9bc6933e9bdb91b6a6acfde524090)), closes [#175](https://github.com/dvalfrid/rigstats/issues/175)
* **history:** log when a session's CSV file can't be opened ([150547f](https://github.com/dvalfrid/rigstats/commit/150547f848b9110b1823dca91f5215bd5c36931c)), closes [#175](https://github.com/dvalfrid/rigstats/issues/175)
* **history:** polish session list and detail UI ([640c87c](https://github.com/dvalfrid/rigstats/commit/640c87c25bf27a36ea4da56e1e55da8df04864db)), closes [#175](https://github.com/dvalfrid/rigstats/issues/175)
* **history:** refresh session list when recording starts or stops ([4401f47](https://github.com/dvalfrid/rigstats/commit/4401f47d617ca1bc5895e3b7ef6b8f6a01726ea2)), closes [#175](https://github.com/dvalfrid/rigstats/issues/175)
* **history:** satisfy newer clippy's unnecessary_sort_by lint ([fef9373](https://github.com/dvalfrid/rigstats/commit/fef937343cb9e6c8667b6dcdb609f3f4e750b016)), closes [#175](https://github.com/dvalfrid/rigstats/issues/175)
* **history:** stop chart y-axis from getting stuck out of range ([92c83e9](https://github.com/dvalfrid/rigstats/commit/92c83e9d19418cd695c9727e87eb3f90a6cb33c9)), closes [#175](https://github.com/dvalfrid/rigstats/issues/175)
* **history:** suffix float literals CI's newer rustc now requires ([0d4a8ec](https://github.com/dvalfrid/rigstats/commit/0d4a8ec2a1a9967ddeeef45571ca673b8bebe021)), closes [#175](https://github.com/dvalfrid/rigstats/issues/175)

## [1.37.0](https://github.com/dvalfrid/rigstats/compare/v1.36.0...v1.37.0) (2026-08-21)


### Features

* **main:** selective per-pixel transparency for Normal/On-Top/Behind ([#101](https://github.com/dvalfrid/rigstats/issues/101)) ([14da1ec](https://github.com/dvalfrid/rigstats/commit/14da1ec074cba9b62f2f253ac6fd08b3f632b533))
* **wallpaper:** support per-pixel opacity in Desktop Wallpaper mode via DirectComposition ([72869a5](https://github.com/dvalfrid/rigstats/commit/72869a517641bd1ca66282a5ba38afe05598b283)), closes [#131](https://github.com/dvalfrid/rigstats/issues/131)
* **winget:** verify declared dependencies against rigstats.exe imports ([9adceaf](https://github.com/dvalfrid/rigstats/commit/9adceaffebf962ccc39fdceb5e9f9021f78b42cc))


### Bug Fixes

* **egui:** suffix Stroke width literals to satisfy float_literal_f32_fallback ([c939e23](https://github.com/dvalfrid/rigstats/commit/c939e230e86f9b58cf8d351478cac117edb19c7e))
* **landscape:** clip grid cells and stop egui's interact_size floor overflowing compact panels ([8dd70fc](https://github.com/dvalfrid/rigstats/commit/8dd70fc7a0baf7291b294142bb8541e9e8cba470)), closes [#171](https://github.com/dvalfrid/rigstats/issues/171) [#172](https://github.com/dvalfrid/rigstats/issues/172)
* **main:** avoid crash at startup when no DX12 adapter is available ([ebb73f5](https://github.com/dvalfrid/rigstats/commit/ebb73f51fe28a30367e2c53625526028a8c84198)), closes [#173](https://github.com/dvalfrid/rigstats/issues/173)
* **wallpaper:** make sparkline graph backgrounds respect dashboard opacity ([791e29f](https://github.com/dvalfrid/rigstats/commit/791e29fa098afbb73dd046db5cd606b7a2e6ec39)), closes [#168](https://github.com/dvalfrid/rigstats/issues/168)
* **wallpaper:** stop scaling sparkline line/gradient by opacity ([95b1977](https://github.com/dvalfrid/rigstats/commit/95b197743d9453dc4043f94c045abbcfe2dbbb83))
* **winget:** match Publisher to installer registry value ([19e09a1](https://github.com/dvalfrid/rigstats/commit/19e09a168f5ed3e023b65db811a483155c1ab3ce))

## [1.36.0](https://github.com/dvalfrid/rigstats/compare/v1.35.2...v1.36.0) (2026-07-08)


### Features

* **status:** restore displays.json in diagnostics export, fix stale docs ([0f2a47a](https://github.com/dvalfrid/rigstats/commit/0f2a47a3df1488b57df8627b4a3b4e91e2df3aa0)), closes [#163](https://github.com/dvalfrid/rigstats/issues/163)
* **ux:** add drag/lock tooltips and a Help/Docs entry pointing to rigstats.app ([9c78b89](https://github.com/dvalfrid/rigstats/commit/9c78b89916db4115cc8777ddfe31ca4762e795d2)), closes [#161](https://github.com/dvalfrid/rigstats/issues/161)


### Bug Fixes

* **autostart:** never let a dev build overwrite the real autostart entry ([435be07](https://github.com/dvalfrid/rigstats/commit/435be07535319af665976ee885e9e4ba92ebac2c)), closes [#160](https://github.com/dvalfrid/rigstats/issues/160)
* **dashboard:** support Fill Screen for landscape and stabilize its scale ([af8a138](https://github.com/dvalfrid/rigstats/commit/af8a1388fd698fd7b825392150f014ff0c0296d6)), closes [#159](https://github.com/dvalfrid/rigstats/issues/159)
* **winget:** pass --repo to gh release list in submit workflow ([a78fd7b](https://github.com/dvalfrid/rigstats/commit/a78fd7b6be1677b6798a1bf082f57341ce3a6588))
* **winget:** skip submission when an update PR is already open ([74d7d32](https://github.com/dvalfrid/rigstats/commit/74d7d323c1b30abfc09e4ab1eab27a014e5e75f3))

## [1.35.2](https://github.com/dvalfrid/rigstats/compare/v1.35.1...v1.35.2) (2026-07-02)


### Bug Fixes

* **header:** stop hostname text from crowding the brand logo ([410318a](https://github.com/dvalfrid/rigstats/commit/410318a27e8f4d698a1f75b7a3a8c9689c9014b2)), closes [#146](https://github.com/dvalfrid/rigstats/issues/146)
* **sidecar:** treat CPU temp/power of 0 as unavailable ([f9c60ff](https://github.com/dvalfrid/rigstats/commit/f9c60ff9e7fcf35db1c95935ca4eb873bcdf88c2)), closes [#148](https://github.com/dvalfrid/rigstats/issues/148)

## [1.35.1](https://github.com/dvalfrid/rigstats/compare/v1.35.0...v1.35.1) (2026-06-24)


### Bug Fixes

* **wallpaper:** bundle host exe in installer + guard against missing host ([474f95f](https://github.com/dvalfrid/rigstats/commit/474f95fde514931bd9288879be5bac5d87528b18)), closes [#136](https://github.com/dvalfrid/rigstats/issues/136)

## [1.35.0](https://github.com/dvalfrid/rigstats/compare/v1.34.0...v1.35.0) (2026-06-24)


### Features

* **settings:** restructure into five tabs and clarify wallpaper mode ([d11d591](https://github.com/dvalfrid/rigstats/commit/d11d591e535a76fea6f4d21e15b20c773ec6b41b)), closes [#128](https://github.com/dvalfrid/rigstats/issues/128)
* **wallpaper:** log host exit code so loader crashes show in diagnostics ([37fcba1](https://github.com/dvalfrid/rigstats/commit/37fcba11e73f7f8ec4234a17116620e651153200)), closes [#133](https://github.com/dvalfrid/rigstats/issues/133)
* **window:** add desktop wallpaper (WorkerW) mode via host process ([37d29d3](https://github.com/dvalfrid/rigstats/commit/37d29d33f5b9e5e95c3e77c7557fd866842d8646)), closes [#122](https://github.com/dvalfrid/rigstats/issues/122)


### Bug Fixes

* **gpu:** read fan Control sensor (%) instead of Fan sensor (RPM) ([6a4a0ce](https://github.com/dvalfrid/rigstats/commit/6a4a0ce5c12990c4c10e5cb0a91f5881c7faf338)), closes [#119](https://github.com/dvalfrid/rigstats/issues/119)
* **power:** sum all GPU powers for System Power GPU row ([e4a1bed](https://github.com/dvalfrid/rigstats/commit/e4a1bed292e32ae1f8297e4885ff37bc3346b1ea)), closes [#120](https://github.com/dvalfrid/rigstats/issues/120)
* **settings:** disable wallpaper-incompatible controls ([9a34526](https://github.com/dvalfrid/rigstats/commit/9a345265de89230bfb37a31c228be4c95510583b)), closes [#124](https://github.com/dvalfrid/rigstats/issues/124)
* **settings:** wrap wallpaper-save banner text within the panel ([acaa3b3](https://github.com/dvalfrid/rigstats/commit/acaa3b321bee57210233abbb3d702c221799107f)), closes [#130](https://github.com/dvalfrid/rigstats/issues/130)
* **status:** show 'Wallpaper host' pipe state instead of red Disconnected ([fea4f1a](https://github.com/dvalfrid/rigstats/commit/fea4f1a40c3f34a9f0e5f67be1a4d2aba6298ae1)), closes [#134](https://github.com/dvalfrid/rigstats/issues/134)
* **wallpaper:** apply display-profile change on Save via host relaunch ([7787c17](https://github.com/dvalfrid/rigstats/commit/7787c170d146e7ccbbc0c35be0dd038a45ec736e)), closes [#127](https://github.com/dvalfrid/rigstats/issues/127)
* **wallpaper:** fit portrait host window to content height ([69a1177](https://github.com/dvalfrid/rigstats/commit/69a1177b868e417866689be17bcc6a850d4e87d3)), closes [#126](https://github.com/dvalfrid/rigstats/issues/126)
* **wallpaper:** graceful host teardown + respawn backoff to stop 0xc0000142 storm ([be5143f](https://github.com/dvalfrid/rigstats/commit/be5143f03f180880950fb9b1f74454a15ba92911)), closes [#132](https://github.com/dvalfrid/rigstats/issues/132)
* **window:** carry dashboard position across profile changes ([7755e1d](https://github.com/dvalfrid/rigstats/commit/7755e1d60e513ca9d6155c119b2a2c44e1ab7d8c)), closes [#125](https://github.com/dvalfrid/rigstats/issues/125)
* **window:** fill the current monitor in Fill Screen mode ([0dafdb7](https://github.com/dvalfrid/rigstats/commit/0dafdb797731bf0f204057a9e2aa2bc0b6af63a3)), closes [#129](https://github.com/dvalfrid/rigstats/issues/129)

## [1.34.0](https://github.com/dvalfrid/rigstats/compare/v1.33.0...v1.34.0) (2026-06-22)


### Features

* **power:** add System Power panel with CPU/GPU breakdown ([7439ad2](https://github.com/dvalfrid/rigstats/commit/7439ad26c0709c00c6b1009cee893850e82f07bb)), closes [#118](https://github.com/dvalfrid/rigstats/issues/118)
* **power:** add user-configurable PSU capacity for power bar scale ([726a49d](https://github.com/dvalfrid/rigstats/commit/726a49d147375c6e11589e7df9998b085842e8a4))


### Bug Fixes

* **gpu:** read AMD video-decode load from naming variants ([75663f0](https://github.com/dvalfrid/rigstats/commit/75663f04c7857d851a1409f7703ca1daf81b6ba4)), closes [#115](https://github.com/dvalfrid/rigstats/issues/115)

## [1.33.0](https://github.com/dvalfrid/rigstats/compare/v1.32.0...v1.33.0) (2026-06-21)


### Features

* **dashboard:** pin the non-floating dashboard to a screen ([9aedbad](https://github.com/dvalfrid/rigstats/commit/9aedbadeda17131175423492766a10fc692dcd59)), closes [#111](https://github.com/dvalfrid/rigstats/issues/111)
* **landscape:** add landscape profiles with adaptive grid layout ([7c037b7](https://github.com/dvalfrid/rigstats/commit/7c037b722b0527de011156867b9fb22297537b67)), closes [#108](https://github.com/dvalfrid/rigstats/issues/108)


### Bug Fixes

* **dashboard:** persist pinned position when switching profiles ([7da9f90](https://github.com/dvalfrid/rigstats/commit/7da9f90113c8ba87f3a9c80beaf230bd104c9df3)), closes [#112](https://github.com/dvalfrid/rigstats/issues/112)
* **landscape:** only target a matching monitor, else use the primary screen ([e258073](https://github.com/dvalfrid/rigstats/commit/e2580735cf9d2dbd6c81519d0e6b20b841a0b441))
* **settings:** disable Fill Screen for landscape profiles ([3f452cd](https://github.com/dvalfrid/rigstats/commit/3f452cd2f1ea685f22949f805f8f3487fe37d481))

## [1.32.0](https://github.com/dvalfrid/rigstats/compare/v1.31.1...v1.32.0) (2026-06-18)


### Features

* **settings:** add fullscreen fill-screen mode for dedicated monitors ([2035105](https://github.com/dvalfrid/rigstats/commit/2035105c5c2dee22e0ff72cbf3f9badca5a4388a)), closes [#83](https://github.com/dvalfrid/rigstats/issues/83)
* **status:** add GPU driver version + stale-driver warning ([58f567e](https://github.com/dvalfrid/rigstats/commit/58f567eda8bc7303e3e371c308d0d0d6582912de)), closes [#81](https://github.com/dvalfrid/rigstats/issues/81)


### Bug Fixes

* **updater:** parse changelog lines with trailing closes references ([c8684e6](https://github.com/dvalfrid/rigstats/commit/c8684e6d630b6ad1dd4fcd5d7fc7214084cdfc3e))

## [1.31.1](https://github.com/dvalfrid/rigstats/compare/v1.31.0...v1.31.1) (2026-06-16)


### Bug Fixes

* **settings:** apply Override Model Name to header panel ([ee2a49f](https://github.com/dvalfrid/rigstats/commit/ee2a49fb5077ddc51860550627508a653858e22b)), closes [#78](https://github.com/dvalfrid/rigstats/issues/78)
* **updater:** reset to Idle on close so Check for Updates reappears ([dba9cd1](https://github.com/dvalfrid/rigstats/commit/dba9cd136047d14a5e499a2752dca0838c5dfd45))

## [1.31.0](https://github.com/dvalfrid/rigstats/compare/v1.30.0...v1.31.0) (2026-06-16)


### Features

* **debug-log:** human-readable timestamps and severity levels ([d1c4cdf](https://github.com/dvalfrid/rigstats/commit/d1c4cdfc86e02077a81fce6c9e3e400e2977d5a6))
* **disk:** show free space, model name, and disk type per drive ([8f1ca46](https://github.com/dvalfrid/rigstats/commit/8f1ca46e2e90fa20c3b9941ebafb1d8cec2246d2))
* **net:** sub-ms ping precision via TCP connect timing ([a7cb110](https://github.com/dvalfrid/rigstats/commit/a7cb11089564eb6c6334d8535e116e0c889bdfbe))


### Bug Fixes

* **cpu:** clip core scroll area to exactly 2 visible rows ([d91e5bb](https://github.com/dvalfrid/rigstats/commit/d91e5bb9372cbfd90cc72303a15cb82614f65fa0))

## [1.30.0](https://github.com/dvalfrid/rigstats/compare/v1.29.0...v1.30.0) (2026-06-15)


### Features

* **net:** add WAN ping, interface subtitle, and larger UP/DOWN numbers ([a03951d](https://github.com/dvalfrid/rigstats/commit/a03951de08db8002f1c53f3994c6b83982cb2081))


### Bug Fixes

* **sensor:** ensure single-file publish and install companion native DLLs ([289be45](https://github.com/dvalfrid/rigstats/commit/289be45de845f7adc2474f8b609e4b6924b10bd3))
* **status:** load diagnostics off the UI thread to stop freezes ([69e2f74](https://github.com/dvalfrid/rigstats/commit/69e2f74506a624f38c2c3bdbd7699d08913ba976))
* **tray:** remove Show/Hide and fix startup panel clipping ([7d25150](https://github.com/dvalfrid/rigstats/commit/7d2515096dbbf6211c1e00d176e4c2f5c0a5f60d))


### Performance Improvements

* **status:** run diagnostics collection off the UI thread; hide sc.exe console ([bf98584](https://github.com/dvalfrid/rigstats/commit/bf98584981c10afe51b63a5a1585599c8781e4fd))

## [1.29.0](https://github.com/dvalfrid/rigstats/compare/v1.28.0...v1.29.0) (2026-06-15)


### Features

* **gpu:** extend panel with hotspot, FAN/VDEC bars, and code cleanup ([600acaf](https://github.com/dvalfrid/rigstats/commit/600acafe65725f7cbd1b5f6f1b7ed474f5465178))


### Bug Fixes

* **diag:** improve diagnostics and fix dark mode for child accounts ([4882f61](https://github.com/dvalfrid/rigstats/commit/4882f61278146dd4507bd8453a470b84139ee26c))
* **updater:** render commit hash links as clickable hyperlinks ([27b4012](https://github.com/dvalfrid/rigstats/commit/27b4012e013225b3b5fff9be86b379dde7e95bc7))
* **updater:** render version headings as clickable hyperlinks ([53d18d0](https://github.com/dvalfrid/rigstats/commit/53d18d051aa696da66e2e400b1a7e55c63e04900))

## [1.28.0](https://github.com/dvalfrid/rigstats/compare/v1.27.2...v1.28.0) (2026-06-14)


### Features

* dialog theme adapts to OS light/dark mode dynamically ([8945891](https://github.com/dvalfrid/rigstats/commit/8945891ad54cae3310e9288af623a5de09c9467e))


### Bug Fixes

* **egui:** clip of bottom panel when switching floating to fixed mode ([e8b2ca8](https://github.com/dvalfrid/rigstats/commit/e8b2ca83b728cd9b832ddea7da43588baca18bb6))
* **egui:** harden against silent failures and panics ([7ed655a](https://github.com/dvalfrid/rigstats/commit/7ed655a85fefd7a4bd2a5e338d5bd526d4bbc8a2))
* **egui:** make shared Mutex locking poison-tolerant ([cef8223](https://github.com/dvalfrid/rigstats/commit/cef82239ee0e3f36e50f137ff86d00e5865d48b7))


### Performance Improvements

* **egui:** cache parsed changelog in updater dialog ([aa789f2](https://github.com/dvalfrid/rigstats/commit/aa789f28cea576d24c24d19bb3729f97750cb1fa))
* **egui:** skip redundant InnerSize viewport command in fixed mode ([e0e2939](https://github.com/dvalfrid/rigstats/commit/e0e29397b589cceb03afea251419850798e019c0))
* **egui:** throttle 'always behind' Z-order enforcement in floating mode ([d68fdef](https://github.com/dvalfrid/rigstats/commit/d68fdefa338007650d5aef48ca96adda6ad1592b))

## [1.27.2](https://github.com/dvalfrid/rigstats/compare/v1.27.1...v1.27.2) (2026-06-14)


### Bug Fixes

* add Tauri minisign signature to latest.json for pre-1.26 clients ([d839a27](https://github.com/dvalfrid/rigstats/commit/d839a2704d96fa30a8991daa4d745cc719850619))
* install lefthook via winget in cargo xtask setup, update docs/setup.md ([da16d4a](https://github.com/dvalfrid/rigstats/commit/da16d4a5c78ce109b14ce457dc5784c68f3b8a1d))

## [1.27.1](https://github.com/dvalfrid/rigstats/compare/v1.27.0...v1.27.1) (2026-06-13)


### Bug Fixes

* correct exe metadata shown in Task Manager and system tray settings ([9784f4e](https://github.com/dvalfrid/rigstats/commit/9784f4e983582dc3a3b6da54a0b4cba7cc877320))

## [1.27.0](https://github.com/dvalfrid/rigstats/compare/v1.26.0...v1.27.0) (2026-06-12)


### Features

* **engine:** replace Tauri/WebView2 with native egui — eliminates WebView2 idle CPU overhead entirely ([28a41e6](https://github.com/dvalfrid/rigstats/commit/28a41e6dc))
* **battery:** new battery panel — charge %, status, time remaining, power draw with warn/crit colour coding ([e5bfb6c](https://github.com/dvalfrid/rigstats/commit/e5bfb6c25))
* **floating:** floating panel mode — detach any panel as its own borderless window, drag freely, lock positions ([1e3c9e1](https://github.com/dvalfrid/rigstats/commit/1e3c9e19f))
* **themes:** five colour presets — Dark Cyan, Dark Purple, Dark Amber, Dark Teal, Dark Rose with live preview ([1ef8a6d](https://github.com/dvalfrid/rigstats/commit/1ef8a6d1))
* **profiles:** side-monitor profiles (FHD/QHD/4K side) with automatic content scaling ([75305e6](https://github.com/dvalfrid/rigstats/commit/75305e60e))
* **settings:** redesigned four-tab settings dialog — Dashboard, Panels, Alerts, Appearance ([cac5fc9](https://github.com/dvalfrid/rigstats/commit/cac5fc9e7))
* **alerts:** dual battery thresholds — charge % (alert below) and power draw W (alert above, discharge only) ([e5bfb6c](https://github.com/dvalfrid/rigstats/commit/e5bfb6c25))
* **gpu:** AMD iGPU support — sums GPU Core + GPU SoC power for accurate total wattage ([d1f3fb1](https://github.com/dvalfrid/rigstats/commit/d1f3fb19e))
* **updater:** background download with progress, in-app changelog display ([f38a673](https://github.com/dvalfrid/rigstats/commit/f38a673dc))
* **brands:** brand logo support for ROG, MSI, Alienware, Razer, Legion, HP Omen, AORUS, Gigabyte, Predator, Taurus ([926d69e](https://github.com/dvalfrid/rigstats/commit/926d69e09))


### Bug Fixes

* **floating:** panels stay behind other windows via WS\_EX\_NOACTIVATE and Win32 SetWindowPos ([ceb8ae2](https://github.com/dvalfrid/rigstats/commit/ceb8ae282))
* **opacity:** window-level opacity via SetLayeredWindowAttributes replaces broken per-pixel alpha ([8661d36](https://github.com/dvalfrid/rigstats/commit/8661d36f7))
* **cpu:** core bars layout — natural label width eliminates dead space at column left edge ([e5bfb6c](https://github.com/dvalfrid/rigstats/commit/e5bfb6c25))

## [1.26.0](https://github.com/dvalfrid/rigstats/compare/v1.25.1...v1.26.0) (2026-06-08)


### Features

* surface Tauri capability-denied errors instead of swallowing them ([f17793d](https://github.com/dvalfrid/rigstats/commit/f17793dc5025056c9ea5df03744f2274eee88025))


### Bug Fixes

* floating panel positions never saved after drag ([7580971](https://github.com/dvalfrid/rigstats/commit/75809711188e521a32b84174748dd277ed1b03c1))
* grant outer-position permission to panel windows so drag positions save correctly ([1673afa](https://github.com/dvalfrid/rigstats/commit/1673afa8ec849b11dd9603a521b765f56631a2dd))

## [1.25.1](https://github.com/dvalfrid/rigstats/compare/v1.25.0...v1.25.1) (2026-06-08)


### Bug Fixes

* improve floating panel position diagnostics for bug reports ([70756c8](https://github.com/dvalfrid/rigstats/commit/70756c801072fa1782a63c03c465e71e65a2cda8))

## [1.25.0](https://github.com/dvalfrid/rigstats/compare/v1.24.0...v1.25.0) (2026-06-06)


### Features

* **logging:** add stats CSV logging with tray recording indicator ([696352b](https://github.com/dvalfrid/rigstats/commit/696352b2ea3c6f58cbd0151e25a41e7e73a86117))

## [1.24.0](https://github.com/dvalfrid/rigstats/compare/v1.23.0...v1.24.0) (2026-06-05)


### Features

* **floating:** add lock-positions toggle to prevent accidental panel moves ([c490349](https://github.com/dvalfrid/rigstats/commit/c490349966369a10784f9c0a98bc9eba31824f02))


### Bug Fixes

* **floating:** correct BASE_PANEL_HEIGHT for CPU panel ([eb108f4](https://github.com/dvalfrid/rigstats/commit/eb108f4a54b884a94ab8fd2dec18ea3525ed8c76))
* **floating:** eliminate frame gap and WebView2 deadlock when toggling ([4963b20](https://github.com/dvalfrid/rigstats/commit/4963b2089d40aa8649159f4a663260fca55f151d))
* **updater:** show update badge when manual check finds a new version ([2d4282d](https://github.com/dvalfrid/rigstats/commit/2d4282d6023607c92b20222c1b9bf6b9deae8d52))
* **windows:** center popup windows on primary monitor when no tray click ([d6676b5](https://github.com/dvalfrid/rigstats/commit/d6676b5cbae69e1d4a54c41f947ae80d3a66a076))
* **windows:** smooth fade-in on show and eliminate white flash ([ea7e973](https://github.com/dvalfrid/rigstats/commit/ea7e9736ee6c3605fe724b17727da8b6d7627598))

## [1.23.0](https://github.com/dvalfrid/rigstats/compare/v1.22.6...v1.23.0) (2026-06-02)


### Features

* **cpu:** display core bars two per row for denser layout ([addf819](https://github.com/dvalfrid/rigstats/commit/addf819beda75af24bbbd2ef3915dc97bbe40cf3))
* **cpu:** make core bars area dynamically fill available panel height ([502074b](https://github.com/dvalfrid/rigstats/commit/502074bd0e019395e6c36234019e70ccf7100a2b))


### Bug Fixes

* **app:** reapply visible panels after profile change to remove blank gap ([e2b3441](https://github.com/dvalfrid/rigstats/commit/e2b3441d25aeb425aa52aec7596c9d51460bfa6f))
* **commands:** restore always_on_top when leaving floating mode ([15a8ef3](https://github.com/dvalfrid/rigstats/commit/15a8ef39c7ea13d86226764f1be0546d2af08b09))
* **diagnostics:** lower status window always_on_top before save dialog ([6e9fd83](https://github.com/dvalfrid/rigstats/commit/6e9fd8351227ee7f935c11f69948e348b1917956))
* **gpu:** merge GPU+VRAM bars onto one row to free space for sparkline ([34d5ead](https://github.com/dvalfrid/rigstats/commit/34d5ead534c9d90e0a9d8d5b111ede3e2088457f))
* **windows:** center all modal windows on the tray monitor consistently ([ce8dcc7](https://github.com/dvalfrid/rigstats/commit/ce8dcc720f77164b53c69c7922bbbda886af315a))

## [1.22.6](https://github.com/dvalfrid/rigstats/compare/v1.22.5...v1.22.6) (2026-05-31)


### Bug Fixes

* **installer:** fix pnputil cmd quoting, use ${VERSION} for version, call pnputil directly without cmd /C ([02a6764](https://github.com/dvalfrid/rigstats/commit/02a6764c6537e91e7481b8aadeeba7fdaa82a2a6))
* **installer:** treat pnputil exit 259 as success on reinstall ([73fbb65](https://github.com/dvalfrid/rigstats/commit/73fbb65e5088dec33b787063f38e70c40f1bb36a))
* **installer:** use Sysnative to bypass WOW64 redirection for pnputil ([ace42bc](https://github.com/dvalfrid/rigstats/commit/ace42bc21008f40fd16a42604824c6149b5d030b))

## [1.22.5](https://github.com/dvalfrid/rigstats/compare/v1.22.4...v1.22.5) (2026-05-31)


### Bug Fixes

* **installer:** add pawnio.inf pre-check and driver store fallback on install failure ([181b369](https://github.com/dvalfrid/rigstats/commit/181b369fcf991ca362179c97c5d4c99f7af0c955))
* **installer:** add version, instdir, timestamp and sc create output to install log ([5c762f6](https://github.com/dvalfrid/rigstats/commit/5c762f6be245fdc81d2c421fd671b5e399a4779a))
* **installer:** use full path to pnputil.exe — not reliably in PATH in elevated NSIS context ([f4907a5](https://github.com/dvalfrid/rigstats/commit/f4907a52c2b8854cc77c97cce0f6bf49bbddf8a6))

## [1.22.4](https://github.com/dvalfrid/rigstats/compare/v1.22.3...v1.22.4) (2026-05-31)


### Bug Fixes

* **gpu:** combine 3D and VDEC into single bar row to prevent sparkline overflow ([0e941f3](https://github.com/dvalfrid/rigstats/commit/0e941f3b99cd241d977ec12078c208795c49a9ae))
* **installer:** use ReadEnvStr to read %PROGRAMDATA% — $COMMONAPPDATA is ([b24313b](https://github.com/dvalfrid/rigstats/commit/b24313b49135d835ecf51021e17f9b72c5fcccdb))

## [1.22.3](https://github.com/dvalfrid/rigstats/compare/v1.22.2...v1.22.3) (2026-05-31)


### Bug Fixes

* **gpu:** add GPU VR SoC as fallback temperature for AMD iGPU (Radeon 890M) ([1988794](https://github.com/dvalfrid/rigstats/commit/1988794a04c1cee593d12dc21aae78c3da24307b))
* **installer:** use $COMMONAPPDATA instead of $PROGRAMDATA in NSIS hook ([3a8a146](https://github.com/dvalfrid/rigstats/commit/3a8a146b6b91f8eaacbef567aea18daab618aa76))

## [1.22.2](https://github.com/dvalfrid/rigstats/compare/v1.22.1...v1.22.2) (2026-05-30)


### Bug Fixes

* ensure PawnIO and .NET 10 changes are included in release ([2a6717b](https://github.com/dvalfrid/rigstats/commit/2a6717b8c773b332df9ff62f16948597de66f6ed))

## [1.22.1](https://github.com/dvalfrid/rigstats/compare/v1.22.0...v1.22.1) (2026-05-30)


### Bug Fixes

* **installer:** fix PawnIO catalog mismatch caused by git line ending conversion ([1bfa927](https://github.com/dvalfrid/rigstats/commit/1bfa92760fc7320ce78b5702560ca41a03789909))
* **installer:** log pnputil output to install log for easier diagnostics ([90e8b52](https://github.com/dvalfrid/rigstats/commit/90e8b52494cfb53f68587df58946833e414a00bb))

## [1.22.0](https://github.com/dvalfrid/rigstats/compare/v1.21.1...v1.22.0) (2026-05-30)


### Features

* **diagnostics:** write sensor tree to file on sidecar start and include in diagnostics ZIP ([0b9a2df](https://github.com/dvalfrid/rigstats/commit/0b9a2df2b935b3e1cbe0689555a144b4601858e2))
* **sidecar:** replace WinRing0 with PawnIO via LHM 0.9.6 ([8f94e36](https://github.com/dvalfrid/rigstats/commit/8f94e367304387149771e289415f0b4bdae2750b))

## [1.21.1](https://github.com/dvalfrid/rigstats/compare/v1.21.0...v1.21.1) (2026-05-30)


### Bug Fixes

* **installer:** use path exclusion for Defender instead of process ([8a2bf99](https://github.com/dvalfrid/rigstats/commit/8a2bf99646a34c1baefb439df57e3c678d930a34))

## [1.21.0](https://github.com/dvalfrid/rigstats/compare/v1.20.0...v1.21.0) (2026-05-29)


### Features

* **diagnostics:** add sidecar log and service status; replace LHM task probe ([1f07487](https://github.com/dvalfrid/rigstats/commit/1f0748730c9ed99afe10aefbaa1bcf76e88d7089))
* **sidecar:** replace LHM HTTP polling with named pipe sensor sidecar ([5867d1d](https://github.com/dvalfrid/rigstats/commit/5867d1df808e982ccf8588be3d25f3e180941167))
* **sidecar:** run as Windows Service with PipeSecurity and auto-restart ([78110b0](https://github.com/dvalfrid/rigstats/commit/78110b018f4d81d0b029e7f689db0233e03cfecd))
* **status:** replace LHM task fields with sidecar service status ([00c9583](https://github.com/dvalfrid/rigstats/commit/00c95837141021b659aee918fab8bd8e77b67420))


### Bug Fixes

* **installer:** add Defender exclusion for rigstats-sensor.exe ([70a7044](https://github.com/dvalfrid/rigstats/commit/70a7044a65e7eb5d4695df59009326e66edd3719))
* **sidecar:** grant full GENERIC_READ rights on pipe ACL ([18279ea](https://github.com/dvalfrid/rigstats/commit/18279ea2e47cc7d97e3e077898ccda2e03e7f18e))

## [1.20.0](https://github.com/dvalfrid/rigstats/compare/v1.19.0...v1.20.0) (2026-05-29)


### Features

* add battery panel and fix clock/header UI issues ([ed7d35d](https://github.com/dvalfrid/rigstats/commit/ed7d35d9574cd7f0bb0a4d7e47b75c6268d21d24))
* **diag:** expand diagnostics ZIP and add regression tests ([3df0868](https://github.com/dvalfrid/rigstats/commit/3df0868fffa73e8c74d400fc192439a16544b1a2))
* **panels:** remove right-click context menu and standardize secondary panel heights to 320px ([5b46c71](https://github.com/dvalfrid/rigstats/commit/5b46c71d8eebcfe7300de9f83e3c68e3415db9b5))
* **settings:** redesign with four-tab UI, battery alerts, and DPI fix ([adac083](https://github.com/dvalfrid/rigstats/commit/adac08314c159480de732600e67f866b7dbc083b))


### Bug Fixes

* remove RAM sparkline and fix SPEED/TYPE detection on laptops ([b0bba5d](https://github.com/dvalfrid/rigstats/commit/b0bba5d4219891cb481bbdfcf1427dca0d4347a4))
* **ui:** sync clock/RAM/battery font size and add battery power colours ([c80d3d2](https://github.com/dvalfrid/rigstats/commit/c80d3d2a9df60c7397be597836f857c5f92a9e91))

## [1.19.0](https://github.com/dvalfrid/rigstats/compare/v1.18.0...v1.19.0) (2026-04-18)


### Features

* **gpu:** add multi-GPU selector and persist preferred GPU to prevent auto-switching ([af23665](https://github.com/dvalfrid/rigstats/commit/af23665dfbfe83be35b49525cb9785c5aa8dd873))

## [1.18.0](https://github.com/dvalfrid/rigstats/compare/v1.17.0...v1.18.0) (2026-04-17)


### Features

* **floating:** add floating panel scale setting with live preview ([8305caf](https://github.com/dvalfrid/rigstats/commit/8305cafb20be2d68bc99533aaa02fb193e6eb42b))

## [1.17.0](https://github.com/dvalfrid/rigstats/compare/v1.16.0...v1.17.0) (2026-04-16)


### Features

* **gpu:** show active GPU when iGPU and dGPU coexist ([c6810ec](https://github.com/dvalfrid/rigstats/commit/c6810ec5cf30ba86396a95f96f317d403cc0120b))


### Bug Fixes

* **ci:** use cargo generate-lockfile to sync Cargo.lock after release ([79d2e15](https://github.com/dvalfrid/rigstats/commit/79d2e1577e844808e2e2ea3362af2a3cd2420757))
* **gpu:** prevent ring clipping when D3D/VDEC bars are visible ([08f1497](https://github.com/dvalfrid/rigstats/commit/08f1497d865121045371635c91afb0991b6a5647))
* **layout:** clip procList from bottom and scale ring-wrap gap in floating panels ([2be2923](https://github.com/dvalfrid/rigstats/commit/2be292302de3b5a7b298378926890f7ada262f70))
* **lhm:** extract temp and power for AMD iGPU (Radeon 890M) ([55173c6](https://github.com/dvalfrid/rigstats/commit/55173c6d988e0809f9f3019ab6bd0b94a912a9bd))
* **lhm:** fall back to GPU Memory Junction for hotspot on laptop GPUs ([39dbd1a](https://github.com/dvalfrid/rigstats/commit/39dbd1a69283dc35df33e059d3fa18d5bfbff785))
* **lhm:** show AMD SVI2 voltage rails in motherboard panel on laptops ([1bee073](https://github.com/dvalfrid/rigstats/commit/1bee073fc8f694098a07a732c74acb12da2e68b0))
* **startup:** reload webview when WebView2 fails to init at Windows boot ([0ce4bb6](https://github.com/dvalfrid/rigstats/commit/0ce4bb64a0f9e385d83e699398fa8149cc1c9e67))

## [1.16.0](https://github.com/dvalfrid/rigstats/compare/v1.15.0...v1.16.0) (2026-04-14)


### Features

* add floating panel layout mode ([78663c2](https://github.com/dvalfrid/rigstats/commit/78663c255d9c5afc38d2cd9d5bab02cf7e96e1bb))


### Bug Fixes

* **floating:** stabilize panel mode sync, drag behavior, and spark history parity ([a4490c5](https://github.com/dvalfrid/rigstats/commit/a4490c5800cef094c3580c5bdebf65ef5f436062))
* **layout:** correct CSS overflow on high-DPI displays ([d7314b5](https://github.com/dvalfrid/rigstats/commit/d7314b5a3a9b9a2da9c35fb3370e1058cb569077))
* **layout:** replace hardcoded sizes with scaled CSS variables across all panels ([2187c7b](https://github.com/dvalfrid/rigstats/commit/2187c7bfca0ed07caae3976b7542b6c1466d7d25))

## [1.15.0](https://github.com/dvalfrid/rigstats/compare/v1.14.0...v1.15.0) (2026-04-02)


### Features

* add process monitor panel ([f498716](https://github.com/dvalfrid/rigstats/commit/f498716dba6073b60d265c5bcd9b4aa09178f961))

## [1.14.0](https://github.com/dvalfrid/rigstats/compare/v1.13.0...v1.14.0) (2026-04-01)


### Features

* add customisable colour themes to the dashboard ([6ecfe9f](https://github.com/dvalfrid/rigstats/commit/6ecfe9f4e253969e5c0581b5b6d9de41d80fbebe))


### Bug Fixes

* update badge click blocked by header window-drag mousedown ([523fb94](https://github.com/dvalfrid/rigstats/commit/523fb942c2239dee7c43624ceb822c90b4771614))

## [1.13.0](https://github.com/dvalfrid/rigstats/compare/v1.12.0...v1.13.0) (2026-03-31)


### Features

* extend GPU panel with memory clock and D3D workload bars ([1f67a11](https://github.com/dvalfrid/rigstats/commit/1f67a11a14592f5249f8139f6e0daecd102ae367))


### Bug Fixes

* handle GitHub release manifest race condition gracefully ([d1a15a1](https://github.com/dvalfrid/rigstats/commit/d1a15a1c3af8f5d1c40ea2d8b395a2e797b437de))

## [1.12.0](https://github.com/dvalfrid/rigstats/compare/v1.11.0...v1.12.0) (2026-03-30)


### Features

* retry WMI hardware detection after startup if fields are missing ([72392ba](https://github.com/dvalfrid/rigstats/commit/72392ba49b8d05c14eb18aee7666fb9e044246f9))
* show read and write separately in storage sparkline ([f17140c](https://github.com/dvalfrid/rigstats/commit/f17140cbab2dcdce96d36bfd542a5d767ae4df1a))


### Bug Fixes

* show both upload and download in network sparkline with correct colours ([181c06b](https://github.com/dvalfrid/rigstats/commit/181c06bc5dfb4e44d76f47b2d27186cfa149bf97))
* truncate long rig name and reject version strings as model name ([edcea41](https://github.com/dvalfrid/rigstats/commit/edcea41878997386893525b6eb24ca224467753b))
* update spark tests to reflect renamed history series ([6a33251](https://github.com/dvalfrid/rigstats/commit/6a33251e538257db82c8454a76c520e70237e0ee))

## [1.11.0](https://github.com/dvalfrid/rigstats/compare/v1.10.1...v1.11.0) (2026-03-27)


### Features

* add Motherboard panel with fans, temps, and voltage rails ([819176e](https://github.com/dvalfrid/rigstats/commit/819176ecffec83945b05a0e28bebdd7fa695eba6))
* redesign dialogs with Windows 11 dark-mode aesthetic ([9a1aa2a](https://github.com/dvalfrid/rigstats/commit/9a1aa2a062bbe666e85bc5103dac940c019f8b21))

## [1.10.1](https://github.com/dvalfrid/rigstats/compare/v1.10.0...v1.10.1) (2026-03-26)


### Bug Fixes

* stop LHM before file extraction to prevent locked DLL errors on update ([a6ca37e](https://github.com/dvalfrid/rigstats/commit/a6ca37e9a7366398de26182245d272d832025c40))

## [1.10.0](https://github.com/dvalfrid/rigstats/compare/v1.9.3...v1.10.0) (2026-03-26)


### Features

* cycle disk drives in pages of three when more than three are present ([f1c55d5](https://github.com/dvalfrid/rigstats/commit/f1c55d5181f1545daf6e9758301ccf58f49c8459))


### Bug Fixes

* GPU sensors, SATA SSD temps, and DDR5 RAM type detection ([9c4b4de](https://github.com/dvalfrid/rigstats/commit/9c4b4de3996571154ba29dda9a92dc1725e4c502))
* sum all disk throughput, LPDDR types, VRAM fallback as Option ([a8028f0](https://github.com/dvalfrid/rigstats/commit/a8028f07399b63d6cc82ba63887928fe4bafbf41))

## [1.9.3](https://github.com/dvalfrid/rigstats/compare/v1.9.2...v1.9.3) (2026-03-25)


### Bug Fixes

* correct CPU temp and power sensor matching for Intel CPUs ([e53ae79](https://github.com/dvalfrid/rigstats/commit/e53ae797e2ad27d50464bb29251d7e181a874380))
* remove set_fullscreen(false) from set_main_height to prevent window shift on save ([10d602e](https://github.com/dvalfrid/rigstats/commit/10d602ed1f737d1562b9f7f98cb8a884534399d8))
* stable window placement and correct CPU sensor parsing ([1501395](https://github.com/dvalfrid/rigstats/commit/1501395dfd726fbfb4c2ff1d0fb2036c2c0812ab))

## [1.9.2](https://github.com/dvalfrid/rigstats/compare/v1.9.1...v1.9.2) (2026-03-25)


### Bug Fixes

* FHD Sidebar profile, GPU dGPU fix, panel-hide window resize ([2b72c27](https://github.com/dvalfrid/rigstats/commit/2b72c2792ee8ff60bf1501ea1b7562428e8b6b20))

## [1.9.1](https://github.com/dvalfrid/rigstats/compare/v1.9.0...v1.9.1) (2026-03-24)


### Bug Fixes

* repair three update-flow bugs ([b2a6b6e](https://github.com/dvalfrid/rigstats/commit/b2a6b6eb3209fc494b1c1d1cad00388dead070d4))

## [1.9.0](https://github.com/dvalfrid/rigstats/compare/v1.8.1...v1.9.0) (2026-03-24)


### Features

* add DDR5/DDR4 DIMM temperature to RAM panel ([4d65740](https://github.com/dvalfrid/rigstats/commit/4d657401a57272814ba4c486fc89021606954e96))
* temperature threshold alerts with configurable thresholds and notifications ([6cac71e](https://github.com/dvalfrid/rigstats/commit/6cac71e1ac6a63b44a572781ccf1e3fd9dcaf327))


### Bug Fixes

* show disk temp when WMI model map is empty; expand diagnostics ([61dbf3f](https://github.com/dvalfrid/rigstats/commit/61dbf3f76c0392cb5c98cc89470b42b108f241f9))

## [1.8.1](https://github.com/dvalfrid/rigstats/compare/v1.8.0...v1.8.1) (2026-03-24)


### Bug Fixes

* repair updater — missing event permission blocked install ([d96795f](https://github.com/dvalfrid/rigstats/commit/d96795f05b0b65f71c6262d71a2ec2b1314cb44a))

## [1.8.0](https://github.com/dvalfrid/rigstats/compare/v1.7.1...v1.8.0) (2026-03-24)


### Features

* add NVMe/SSD temperature display to disk panel ([8ab3187](https://github.com/dvalfrid/rigstats/commit/8ab3187ca2e264901ecf5fa580b66aa2678f6934))


### Bug Fixes

* write install.log to ProgramData instead of AppData ([eb968ac](https://github.com/dvalfrid/rigstats/commit/eb968acc80d1698ea9e8b03926c89004a40206fd))

## [1.7.1](https://github.com/dvalfrid/rigstats/compare/v1.7.0...v1.7.1) (2026-03-23)


### Bug Fixes

* **updater:** show full changelog history and polish no-update view ([b6ed4dd](https://github.com/dvalfrid/rigstats/commit/b6ed4dd1091e56a6b563c6d1d96fd0a853c74306))

## [1.7.0](https://github.com/dvalfrid/rigstats/compare/v1.6.0...v1.7.0) (2026-03-23)


### Features

* **updater:** move changelog to updater dialog and refine UX ([b14739c](https://github.com/dvalfrid/rigstats/commit/b14739c331a9b81790b94d540ad168cbe16297a4))

## [1.6.0](https://github.com/dvalfrid/rigstats/compare/v1.5.1...v1.6.0) (2026-03-23)


### Features

* **updater:** add auto-update with background check and progress UI ([3114d2d](https://github.com/dvalfrid/rigstats/commit/3114d2d8949f54bb71b52797d0ca61689d032c50))


### Bug Fixes

* remove window decorations and force Node 24 in CI ([e2cb4fd](https://github.com/dvalfrid/rigstats/commit/e2cb4fd60e775bfd91dcdf7042f69619248980ee))

## [1.5.1](https://github.com/dvalfrid/rigstats/compare/v1.5.0...v1.5.1) (2026-03-22)


### Bug Fixes

* **lhm:** detect Intel CPU temperature via priority sensor list ([43c58b3](https://github.com/dvalfrid/rigstats/commit/43c58b3d981c381e77bb3600bebd431b05e6c46a))

## [1.5.0](https://github.com/dvalfrid/rigstats/compare/v1.4.0...v1.5.0) (2026-03-21)


### Features

* **diagnostics:** add installer log to diagnostics ZIP and pretty-print all JSON files ([04611e6](https://github.com/dvalfrid/rigstats/commit/04611e6bbfd187763172ff76fdf2d70e58a25bc0))


### Bug Fixes

* **hardware:** add PowerShell fallback for model name detection and filter placeholder values ([bf1b5b5](https://github.com/dvalfrid/rigstats/commit/bf1b5b55f516f4bba7f10a87ca8cd4b90b4e96a8))
* **lhm:** detect Intel CPU temperature via priority sensor list (Core (Tctl/Tdie) → CPU Package → Core Average)
* **settings:** auto-detect model name immediately when field is cleared ([3b3e4f8](https://github.com/dvalfrid/rigstats/commit/3b3e4f8e0d679c773d51f05a7675f4817d77a183))

## [1.4.0](https://github.com/dvalfrid/rigstats/compare/v1.3.1...v1.4.0) (2026-03-21)


### Features

* **autostart:** add launch-at-startup toggle to Settings ([c69057c](https://github.com/dvalfrid/rigstats/commit/c69057cf20402b5c8c1478004a83e28de1ef168c))
* **ui:** add drag-to-reorder panel ordering ([2fb5f92](https://github.com/dvalfrid/rigstats/commit/2fb5f92ea4ff6d2c9e89ffc6bbddb3ddcfe43339))


### Bug Fixes

* **ui:** add consistent hover animations to all dialog buttons and panel toggles ([d203fd0](https://github.com/dvalfrid/rigstats/commit/d203fd01ad5de4889f80f3e1db1431f309fc8d77))

## [1.3.1](https://github.com/dvalfrid/rigstats/compare/v1.3.0...v1.3.1) (2026-03-20)


### Bug Fixes

* **lhm:** fix scheduled task setup and improve diagnostics ([dc6c25c](https://github.com/dvalfrid/rigstats/commit/dc6c25c4247af0fcd18f66dd99889f27345d5606))

## [1.3.0](https://github.com/dvalfrid/rigstats/compare/v1.2.2...v1.3.0) (2026-03-20)


### Features

* **about:** add changelog viewer with version history ([a99f6e4](https://github.com/dvalfrid/rigstats/commit/a99f6e484d3caabf67b7cca51a0e4434d4c838bf))
* **diagnostics:** add display topology to diagnostics export ([801fb86](https://github.com/dvalfrid/rigstats/commit/801fb86295189b4ed0fea9584fc3709f988d93e0))
* rebrand to RIGStats and add SEO + custom domain support ([309ae48](https://github.com/dvalfrid/rigstats/commit/309ae48ee73f363fafeaf3ed144c4c9fc1e03e18))
* **website:** add product website with GitHub Pages deployment ([bc35a02](https://github.com/dvalfrid/rigstats/commit/bc35a021c70895ea7c75e4cac55b5d66d3c12b1c))

## [1.2.2](https://github.com/dvalfrid/rigstats/compare/v1.2.1...v1.2.2) (2026-03-20)


### Bug Fixes

* fill dialog shell to window height and pin buttons to bottom ([c6114b7](https://github.com/dvalfrid/rigstats/commit/c6114b7a8f229516dcd9e6e6e0b84a7ed5c4fbc2))

## [1.2.1](https://github.com/dvalfrid/rigstats/compare/v1.2.0...v1.2.1) (2026-03-20)


### Bug Fixes

* correct Cargo.toml version to 1.2.0 and add release-please marker ([337fbde](https://github.com/dvalfrid/rigstats/commit/337fbde6761610c8e64539cec4546a02457b53df))

## [1.2.0](https://github.com/dvalfrid/rigstats/compare/v1.1.0...v1.2.0) (2026-03-19)


### Features

* **display:** add profile-aware dashboard layouts with live size preview and monitor fallback improvements ([31ba3a2](https://github.com/dvalfrid/rigstats/commit/31ba3a22ceea8e05478bc8bc23c0b1234491792e))

## [1.1.0](https://github.com/dvalfrid/rigstats/compare/v1.0.1...v1.1.0) (2026-03-14)


### Features

* add Collect Diagnostics export to Status dialog ([745ef04](https://github.com/dvalfrid/rigstats/commit/745ef04aa1b526c05c3da7698f65731cb6dd59e7))
* add panel visibility control + live preview and unify dialogs to ultra-compact layout ([73323b1](https://github.com/dvalfrid/rigstats/commit/73323b13210190332e2106e020f0571c999acc8d))
* Add support for Acer, Alienware, Gigabyte, HP Omen, Lenovo, MSI, Razer ([7b0b99f](https://github.com/dvalfrid/rigstats/commit/7b0b99f0c0cb1bd5b5b72e57854d764b4947803f))


### Bug Fixes

* eliminate memory leaks from reqwest client churn and orphaned Tauri listeners ([0a7cbf7](https://github.com/dvalfrid/rigstats/commit/0a7cbf7c8e3a3ffe23e5fc65ad2c1651c061ef05))

## [1.0.1](https://github.com/dvalfrid/rigstats/compare/v1.0.0...v1.0.1) (2026-03-14)


### Bug Fixes

* **Fix installation and debugging:** Fix installation and Status page for debugging ([2efb9bb](https://github.com/dvalfrid/rigstats/commit/2efb9bb7fa17fa328ba74f3eb351d0d7e769d109))
* Remove support for msi and some UI fixes ([0e676b3](https://github.com/dvalfrid/rigstats/commit/0e676b36646190d6e9b5e3e49dbee2aee73c3db4))

## 1.0.0 (2026-03-14)


### Miscellaneous Chores

* bootstrap first release ([9b40fc4](https://github.com/dvalfrid/rigstats/commit/9b40fc4a5e893cd57d1d710a2dfb54877b9b99e8))
