# Derleme, çekim ve görsel kaynaklar

[Başlangıç](../README.md) · [Multiplayer](multiplayer.md) · [Oynanış](oynanis.md)

## Kaynak ve uyarlama

Harmony Arena ana dalının 24 Aralık 2026 tarihli `97e601a` sürümü esas alındı. Bu sürüm Colossus’un yeni yumruk ilerleyişini ve siper kırma davranışını içerir. Oyuncu kameraya göre hareket eder. 3B nişan ve havadaki hareketler için Susuki’de zemin izdüşümü, yükseklik işareti ve yakın hedefleri çerçeveleyen kamera kullanılır. Avlunun ölçeğine uyması için bazı menziller, hızlar, çarpışma hacimleri ve efektler uyarlanmıştır.

Ölçekler `src/bin/field/tempo.rs` içinde. 3B oyundaki bir metre, karakter adımlarında 40 birim, uzun menzilli saldırılarda 22,5 birim, kalıcı alanlarda 16 birim ve eğimli hava hareketlerinde 14 birim olarak ele alındı. Bu sayede hızlı atılımlarda hedefi, zemini ve karakteri birlikte izlemek mümkün. Önceden istenen %30 hız artışı Kumbaba ve Scorch’un ilgili hareketlerinde, Mirage ve Lava Wave’de korunuyor. Oyun 120 Hz’de hesaplanıyor. Tempo ve karşılaştırma videoları 60 FPS ve gerçek hızda. Tanıtımda bazı anlar ağır çekimde gösterilir.

Antrenmanda mankenler toplam hasarı ve durum etkilerini gösterir. Can sıfıra inince karakter aldığı darbenin yönünde savrulur ve üç saniye sonra geri döner. Antrenman siperi yalnızca avluda kullanılabilir. Çevrimiçi maçta vuruşlar diğer oyuncunun konumunu, yüksekliğini, kalkanını ve durum etkilerini kullanır.

## Susuki

[Susuki v0.3.0](https://github.com/Baylel-Games/susuki/tree/1173718a469456c565fa6a9fd8d44e0253427e7a) sürümünü `1173718` commit’inden kullanıyoruz. Motor, görselleri önceden hazırlamayı, standart tuş eşlemelerini, farklı yazı tiplerini ve renkli gölgeleri destekliyor. [Yerel uyarlamalar](../vendor/susuki/UPSTREAM.md) ve [sinematik API](../vendor/susuki/docs/cinematics.md) motorun yanındadır.

İndeksli doku düzlemlerinin şeffaf kenarları çalışma anında atlanır. Kaynak görüntüler, palet ve piksel konumları aynı kalır. Katmanları doğrulamak için `cargo test --release --locked --bin field indexed_sheets_recover_sprite_colours_glow_and_transparency_in_every_bank` çalıştır.

## Derleme ve kontrol

Hazır PNG katmanları, portreler, sesler ve arayüz paketi derleme sırasında uygulamaya gömülür. Oyun kapalıyken PowerShell’de proje dizininden çalıştır.

```powershell
New-Item -ItemType Directory -Force -Path out | Out-Null
cargo test --release --locked --no-fail-fast
cargo build --release --locked --bin field
Copy-Item -LiteralPath target/release/field.exe -Destination Harmony-Arena.exe
.\Harmony-Arena.exe
```

### Windows’ta hızlı açılış

İlk kareyi hızlandırmak için tam kadronun dokularını bir kez hazırla. Oyun açılırken çalıştırılabilir dosyayla aynı adı taşıyan `.susuki` klasörünü otomatik bulur.

```powershell
.\Harmony-Arena.exe --bake Harmony-Arena.susuki
.\Harmony-Arena.exe
```

Dosyayı yeniden adlandırırsan klasörün adını da değiştir. Motor veya görseller güncellendiğinde klasörü yeniden üret. Gömülü kaynaklarla karşılaştırmak veya farklı bir görsel kümesi kullanan bir sahneyi denemek için `--source-assets` ekle. Web sürümü, kendi paketindeki hazır dokuları parça parça yüklemeye devam eder.

### Windows paketini oluşturma

Proje dizininde Python 3 ve Rust ile aşağıdaki komutu çalıştır. Betik paylaşılacak oyunu ayrı bir klasörde derler, MSVC çalışma zamanını oyuna bağlar, yerel dosya yollarını kaldırır ve otomatik testleri çalıştırır. Oyun, Türkçe başlangıç kılavuzu ve lisanslar birlikte paketlenir. Paylaşmadan önce ZIP içindeki dosyalar denetlenir.

~~~powershell
python art/windows/package.py
~~~

### Yetenek kartları ve kontroller

Denge değişikliğini yeteneğin kullandığı sabitte, hesaplama fonksiyonunda veya animasyon verisinde yap. Örneğin Varek’in C hasarını [varek.rs](../src/bin/field/roster/varek.rs) içindeki `STAKE_DAMAGE` belirler. Yeniden derlediğinde kahraman seçimi, maç ekranı ve web rehberi güncel değeri gösterir.

[Kart kodu](../src/bin/field/roster/skill_info.rs) oyun verilerine etiket, birim ve açıklama ekler. Yeni bir değer gösterirken doğrudan oynanış kodundaki sabiti veya fonksiyonu kullan. Hasar ve kalkan için temel miktarı, çoklu vuruşlar için `scaled!`, sabit menzil ve süre için `fixed` ve `secs` kullan. [Maç kartı](../src/bin/field/roster/hud/skill_card.rs) Twin Gates’te oyuncunun güncel `Progress::bonus()` değerini uygular. Seçim ekranı ve web rehberi temel değerleri gösterir.

[Kontrol tercihleri](../src/bin/field/roster/duel/settings.rs) Windows’ta `audio.json` ile aynı dizindeki `controls.json` dosyasına, tarayıcıda `afor-controls` anahtarına kaydedilir. Kahraman için özel seçim yapılmayan tuşlar her zaman güncel genel ayarı izler. [Nişan ve onay](../src/bin/field/roster/duel/session/casting.rs) istemcide işlenir. Simülasyona yalnızca onaylanmış yetenek komutu gider.

### Ses paneli ve müzik

[Ses ayarları](../src/bin/field/roster/duel/settings.rs) çevrim içi simülasyonun dışında çalışır. Kayıt yolu Windows’ta `%LOCALAPPDATA%\Baylel Games\Harmony Arena 2.5D\audio.json`. Her satır 0–100 aralığında bir düzeydir. Fareyle ayar yaparken düğmeyi bırakınca dosya yenilenir. **M** geçici sessize alır. Kayıt klasörü yazılamıyorsa oturumdaki ayar uygulanır ve panel uyarı gösterir.

[Crossing](../assets/audio/crossing.flac), Sound ile bu oyun için üretilen geçici enstrümantal parça. [loop.py](../art/audio/loop.py) 144 saniyelik stereo kayıttan 136 saniyelik döngü üretir. Son bölümdeki iki ölçü açılışla örtüşür. Uygulama 44,1 kHz stereo FLAC dosyasını içerir. Kaynak WAV derleme için gerekmez. Parça ilk tuş veya tıklamayla başlar. Karakter seçiminde bir yeteneği dinlediğinde müzik geçici olarak kısılır. F10 tanıtımı kendi ses kaydını kullanır.

v0.4.0 Windows paketinde varsayılan seviyelerle kaydettiğimiz 150 saniyelik `siege-mix` sahnesinin tümleşik ses yüksekliği −23,9 LUFS, en yüksek gerçek tepe değeri −4,4 dBTP oldu. Müzik 136. saniyede başa döner. Aşağıdaki `music` kaydı bu geçişi de içerir.

`--bench` kişisel tercih dosyasını kullanmaz. `music` parça döngüsünü, `siege-mix` maç seslerini müzikle, `siege-switch` aynı oyuncu için on kahramanı sırayla kaydeder. `audio` menüdeki ses panelini gösterir. `siege-menu` 600. karede bot maçını durdurup paneli açar. Efekt karşılaştırmaları için `soundcheck`, `siege` ve kahraman sahnelerinde müzik kapalıdır.

~~~powershell
.\Harmony-Arena.exe --bench --scene music --frames 8620 --size 480x270 --wav out/music.wav
.\Harmony-Arena.exe --bench --scene siege-mix --frames 5200 --size 802x452 --wav out/mix.wav
.\Harmony-Arena.exe --bench --scene siege-menu --ui keys --frames 600 --size 960x540 --shot out/menu.png
.\Harmony-Arena.exe --bench --scene siege-switch --ui keys --frames 1950 --size 960x540 --shot out/switch.png
cargo test --release --locked --bin field duel::settings::
cargo test --release --locked --bin field local_and_remote_switches_reconcile_across_both_maps
~~~

### Oyun içi sesler ve görsel efektler

Seçim ekranında aynı yetenek simgesine birkaç kez tıklayarak sesin farklı hâllerini dinleyebilirsin. `--bench --scene soundcheck` seçim ekranındaki yetenekleri sırayla çalar. Varsayılan 3.000 karelik sınır tüm sesler için yetmez. Yüksek bir sınır verirsen son sesin ardından kayıt kendiliğinden biter. `flow` örneği ilk yedi kahramanı kaydeder. Saya, Varek ve Master Ghoul’u da kaydetmek için `--frames 5000` kullan.

~~~powershell
.\Harmony-Arena.exe --bench --scene soundcheck --frames 8058 --ui keys --size 800x450 --wav out/soundcheck.wav
.\Harmony-Arena.exe --bench --scene flow --ui keys --size 960x540 --frames 3500 --wav out/combat.wav
cargo test --release --locked --bin field duel::sfx::
~~~

Sekiz kahramanın saldırılarını ve isabetlerini peş peşe karşılaştırmak için [maç simülasyonunu kullanan ses testini](../src/bin/field/roster/duel/sfx/feedback_tests.rs) çalıştır. Stereo kayıtta sırasıyla Star Boy (Radiant), Scorch, Abar’aku, Kumbaba, Colossus, Saya, Bekonto ve Elder var. Test ses kartına ihtiyaç duymaz.

~~~powershell
New-Item -ItemType Directory -Force out | Out-Null
$env:HARMONY_SFX_WAV = "$PWD\out\hero-sfx.wav"
cargo test --release --locked --bin field roster_sound_reel
Remove-Item Env:HARMONY_SFX_WAV
~~~

- Sound ile hazırlanmış 39 özgün kayıttan kesilen 221 parça, 44,1 kHz tek kanallı PCM olarak [field.pcm](../assets/audio/field.pcm) içinde. [trim.py](../art/audio/trim.py) ses bankasıyla birlikte [parça dizinini](../src/bin/field/roster/duel/sfx/stems.rs) üretir. Oyunu derlemek için ham WAV dosyalarına gerek yok. Kaynak kayıtlarla yeniden düzenleme yapacaksan NumPy ve `python art/audio/trim.py <WAV-klasörü>` kullan. Betikteki `CUTS` anahtarları dosya adlarıdır.
- [patches.rs](../src/bin/field/roster/duel/sfx/patches.rs) içindeki her efektin süresi milisaniye cinsinden belirtilir. Katmanlar seçenekler, seviye yüzdesi, hız yüzdesi ve gecikme sırasını izler. Her efekt için iki ila beş katman tek sese karıştırılır. Dört varyasyon karışık sırayla çalar. Art arda aynı varyasyon seçilemez.
- [sfx.rs](../src/bin/field/roster/duel/sfx.rs) basılı tutulan hareketlerde 500 ms’lik farklı kayıt parçalarını 250 ms aralıkla üst üste bindirir. Aynı saldırı kahramana ve yanındaki minyonlara birden isabet ederse kahramanın darbe sesi öncelik alır. Simülasyonun aynı karesini yeniden oynatmak sesi tekrarlamaz. Kule hedefi, core kilidinin açılması ve core’a saldırı uyarıları mesafeden bağımsızdır. Taş ve kristalin çatlama sesleri yapıya yaklaştıkça güçlenir.
- `fast_attacks_have_a_clear_lead_in_every_take` testi, 44 hızlı eylem ve isabet sesinin 176 varyasyonunda belirgin sesin başladığı anı ölçer. İlk 50 ms içinde, en az bir milisaniyelik dilimin RMS seviyesi en güçlü 50 ms’lik bölümün RMS seviyesinin %12’sini aşmalı. Ses kartı ve ağ gecikmesi bu ölçüme dahil değildir.
- [accents.rs](../src/bin/field/roster/accents.rs) ve sesler, simülasyonun başarılı eylem sayaçlarını okur. Yeni efekt çizimleri için `node art/roster_fx.mjs` çalıştır. Hasar, hedef seçimi, mermi süresi ve oyun içi tanıtım bu sunum katmanından bağımsızdır.

<details>
<summary>Uzun maçlarda ses seviyesi</summary>

Windows paketinde altı `--bench --scene siege-KAHRAMAN` kaydının toplam 53 dakika 42 saniyelik stereo sesini taradık. Bu çekimler maçları, sonuç ekranlarını ve rövanş açılışlarını kapsıyor. Hiçbir örnek dijital tavanı görmedi. En yüksek örnek −4,00 dBFS oldu. Her kaydın en yüksek 100 ms RMS seviyesine ulaştığı bölümü ayrıca dinledik. Son sütun bu bölümlerin başlangıçlarını gösterir.

| Sahne | Kare | En yüksek örnek | En yüksek RMS (100 ms) | Başlangıç |
|---|---:|---:|---:|---:|
| `siege-kumbaba` | 34.800 | −6,43 dBFS | −18,62 dBFS | 379,80 sn |
| `siege-scorch` | 43.380 | −5,03 dBFS | −15,50 dBFS | 17,53 sn |
| `siege-abaraku` | 21.840 | −4,57 dBFS | −16,60 dBFS | 148,79 sn |
| `siege-colossus` | 30.300 | −4,00 dBFS | −15,05 dBFS | 375,23 sn |
| `siege-bekonto` | 25.020 | −6,23 dBFS | −18,13 dBFS | 60,36 sn |
| `siege-starboy` | 37.980 | −5,65 dBFS | −15,92 dBFS | 426,46 sn |

~~~powershell
.\Harmony-Arena.exe --bench --scene siege-starboy --ui keys --frames 37980 --turn 0 --tilt 40 --size 802x452 --wav out/starboy.wav
~~~

</details>

<details>
<summary>Hangi tuş hangi sesi başlatır?</summary>

Bu tabloda seçim ekranındaki ilk seslerin `Fx` adları var. Bir sesi değiştirmek için [ses tanımlarında](../src/bin/field/roster/duel/sfx/patches.rs) ilgili adı ara. Oyunda kombo, mühimmat, havadaki durum ve isabet olayları ayrıca değerlendirilir.

| Tuş | Kumbaba | Scorch | Abar’aku | Colossus | Bekonto | Star Boy |
|---|---|---|---|---|---|---|
| Sol tık | `Cut` | `Orb` | `Ray` | `Punch` | `Bolt` | `Twin` |
| Sağ tık | `Guard` | `Triple` | `CollapseOrb` | `Tackle` | `Impale` | `Cannon` |
| C | `Sandwhirl` | `Giant` | `GravityPreview` | `Glacier` | `Hounds` | `LightKick` |
| Q | `Eruption` | `Bombard` | `Barrier` | `Block` | `CastNet` | `Path` |
| E | `MirageStep` | `Wave` | `Mirror` | `Blizzard` | `ArmTrap` | `Barrage` |
| R | `FlurryPreview` | `Inferno` | `Eclipse` | `Fault` | `Sky` | `Divine` |
| Shift | `Rush` | `FlameDash` | `RiftStep` | `Roll` | `Dodge` | `Flicker` |
| Boşluk | `Cyclone` | `Lift` | `Levitate` | `Leap` | `Hop` | `StarLeap` |

Seçim ekranında süreli iki yeteneğin kısa önizlemesi çalar. Maçta seslerin devamını aşağıdaki olaylar belirler.

- **Star Boy (Radiant)** sol tıkta iki el arasında geçerken `Twin` sesinin perdesi değişir. Işık hedefe değdiğinde daha tok bir `Glint` duyulur. E’nin bağımsız atışları `Satellite` kullanır.
- **Scorch** ateş topuyla vurduğunda `Burn`, büyük ateş topuyla vurduğunda `Blast` çalar. Lav ve göktaşlarının ayrı isabet sesleri var. Boş zemindeki veya siperdeki patlama için çarpma noktasında `Fizzle` ya da `ScorchedStone` duyulur.
- **Abar’aku** sol tıkla yerde bir boşluk açıp C’ye bastığında `Gravity` ile 0,30 saniyelik uyarıyı başlatır. İki saniyelik çekiş boyunca `Vortex` boşluğun konumundan gelir. Son çeyrek saniyede `VortexEnd` devreye girer. Sağ tıkla erken patlatırsan çekişin devamı kesilir ve `CollapseOrb` çalar.
- **Kumbaba** R’ye bastığında `Flurry` başlar. İlk dört gölge belirdikçe `ShadeArc`, beşincide `LastArc` duyulur. Yarıda kesilen vuruşlar sessiz kalır.
- **Colossus** C’de yerden çıkan yumruğa `IceBreak` eşlik eder. Rakibe isabet ederse `Crush` da duyulur. E’nin patlamasında `Rime` tek kez çalar. Shift’i yarıda durdurduğunda `RollingRock` yavaşça söner.
- **Bekonto** ok havadayken mühimmat değiştirse bile isabette ok üzerindeki uç duyulur. Hedefi donduran ok `FreezeTip` kullanır. Zehir hasarı sonraki vuruşu susturmaz. Q ağı yakaladığında `Snag`, köpekler ısırdığında `Bite` hedefin konumundan gelir. E’nin kapanı boşta da tetiklenebilir. Yalnızca yakaladığı hedefte `Clamp` çalar.

</details>

### Twin Gates çekimleri

Harita kaynakları [siege.mjs](../art/siege.mjs), [siege.wgsl](../src/bin/field/siege.wgsl) ve [siege](../src/bin/field/roster/duel/siege) içinde. `node art/siege.mjs` ile kule, core, çeşme, koridor minyonları, kamp muhafızları, mancınık, iyileştirme küresi, ağaç ve kıyı çizimlerini yenileyebilirsin. Katmanlar `assets/siege` altında hazırdır. [Denge testinin yönergeleri](twin-gates.md#denge-kontrolü) isteğe bağlıdır.

~~~powershell
.\Harmony-Arena.exe --scene twin-gates
.\AFOR.exe --bench --scene siege-map --turn 0 --tilt 58 --size 1920x946 --frames 540 --shot out/field.png
.\AFOR.exe --bench --scene siege-middle --turn 0 --tilt 58 --size 1600x746 --frames 540 --shot out/middle.png
.\AFOR.exe --bench --scene siege-plan --turn 0 --tilt 40 --size 960x540 --ui keys --frames 684 --shot out/plan.png
.\AFOR.exe --bench --scene siege-reinforcements --turn 0 --tilt 52 --size 1080x608 --frames 581 --shot out/mega.png
.\Harmony-Arena.exe --bench --scene siege-bekonto --turn 0 --tilt 40 --size 960x540 --ui keys --frames 1400 --shot out/fight.png --wav out/fight.wav
~~~

`siege-fountain` dış kulenin arkasındaki çeşmeyi ve 90. karede G ile başlayan iyileşmeyi, `siege-camp` Bruiser kampını, `siege-outer-camp` mancınık kampını, `siege-base` core savunmasını, `siege-gate` eski taş kapıyı, `siege-forest` kuzey ormanını, `siege-south` güney yolunu, `siege-skills` açılıştaki yetenek seçimini gösterir. `twins` ve `twins-plan` dört kişilik oyun ve taktik harita görünümleridir.

`siege` iki botu karşılaştırır. `siege-kumbaba`, `siege-scorch`, `siege-abaraku`, `siege-colossus`, `siege-bekonto` ve `siege-starboy` izlenen kahramanı seçer. `siege-rival` diğer istemcinin görünümünü, `siege-wave` güney koridorundaki birlikleri gösterir. `siege-push` rakip kahraman müdahale etmeden gerçekleşen kuşatmayı ve bitişi sınar.

### Twin Gates performansı

25 Aralık 2026’da v0.6.0 Windows x64 sürümü Radeon RX 9070 XT üzerinde Vulkan ve açık ışıklandırmayla ölçüldü. Susuki’nin `--bench` çıktısı işlemciyle ekran kartının birlikte tamamladığı kare süresini verir. Ağ testleri aynı bilgisayarda çalışırken her sahne bir kez ölçüldü. Pencere yenilemesi, internet gecikmesi ve tuşa basıldıktan sonra geçen süre bu ölçüme dahil değildir.

| Sahne | Çözünürlük | Dönüş ve eğim | Kare | Ortalama | En yavaş %1 |
|---|---:|---|---:|---:|---:|
| `siege-map` | 1920 × 1080 | 0° ve 58° | 3.600 | 1,339 ms | 1,661 ms |
| `siege-bekonto` | 1920 × 1080 | 0° ve 40° | 3.600 | 1,583 ms | 1,939 ms |
| `siege-starboy` | 1920 × 1080 | 45° ve 38° | 3.600 | 1,784 ms | 6,971 ms |
| `twins` | 1920 × 1080 | 0° ve 40° | 2.500 | 1,590 ms | 1,945 ms |
| `siege-map` | 3840 × 2160 | 0° ve 58° | 1.800 | 3,200 ms | 3,734 ms |

~~~powershell
.\Harmony-Arena.exe --bench --scene siege-map --size 1920x1080 --turn 0 --tilt 58 --frames 3600 --ui keys
~~~

v0.3.0’da uzun süreli kontrol için `siege-scorch` sahnesini 802 × 452 çözünürlükte 74.200 kare (20 dakika 37 saniyelik simülasyon) çalıştırdık. İlk yüklemeden sonra iki saniyede bir ölçülen Windows işlem belleği 452–457 MiB aralığında kaldı. Kayıt sırasında Susuki WAV’a yazacağı örnekleri bellekte tuttuğundan, bellek karşılaştırmasını `--wav` ve `--video` olmadan yap.

### Dört kişilik maçların ekranları

Örnek lobi kodları yalnızca arayüzü göstermek içindir. Bu sahneler internete bağlanmaz. Gerçek bağlantı ve dört süreçli maç testleri [çevrim içi oyun belgesinde](multiplayer.md) yer alıyor.

~~~powershell
.\Harmony-Arena.exe --bench --scene lobby-twin --size 640x360 --ui keys --frames 2 --shot out/lobby.png
.\Harmony-Arena.exe --bench --scene join-key --size 320x180 --ui keys --frames 2 --shot out/join.png
.\Harmony-Arena.exe --bench --scene ffa --size 800x450 --ui keys --frames 18 --shot out/ffa.png
.\Harmony-Arena.exe --bench --scene twins-east --size 800x450 --ui keys --frames 63 --shot out/2v2.png
.\Harmony-Arena.exe --bench --scene twins-plan --size 640x360 --ui keys --frames 30 --shot out/2v2-map.png
~~~

### Tanıtım ve kısa çekim

**F10** oyunda tanıtımı açar. **Space** atlar, **M** sesi açar veya kapatır. Geçici müzik ve efektler proje için Sound ile üretildi. Tanıtımın sesleri `assets/trailer` içinde. Betiklerde Node.js 24 ve PATH üzerindeki FFmpeg kullanılır.

Aşağıdaki ilk beş komut ağ bağlantısı kurmadan oda ekranını, örnek bir düelloyu, rövanşı ve Kumbaba’nın Mirage yeteneğini iki oyuncunun gözünden gösterir. Son üç komut Node.js ve FFmpeg kullanır. Susuki’nin `Sequence` zaman çizelgesi 2.400 kareyi ve stereo sesi üretir. Betik 960 × 540 piksel kaydı 1080p için tam iki kat büyütür ve küçük bir telefon kopyası çıkarır. Dikey sürümde motor kamerayı ve kahraman kartlarını 540 × 960 piksele göre yeniden yerleştirir. Karakterler, kamera hareketleri, başlıklar, VFX ve çarpışmalar motor içinde çizilir.

```powershell
.\Harmony-Arena.exe --bench --scene online --ui keys --frames 2 --shot out/room.png
.\Harmony-Arena.exe --bench --scene duel --ui keys --frames 640 --shot out/duel.png --wav out/duel.wav
.\Harmony-Arena.exe --bench --scene rematch --ui keys --frames 2 --shot out/rematch.png
.\Harmony-Arena.exe --bench --scene duel-mirage --ui keys --frames 190 --shot out/owner.png
.\Harmony-Arena.exe --bench --scene duel-rival --ui keys --frames 190 --shot out/rival.png
node art/trailer.mjs .\Harmony-Arena.exe
node art/trailer.mjs .\Harmony-Arena.exe --vertical
node art/trailer.mjs .\Harmony-Arena.exe --snare
```

`--snare` ile 5 saniyelik Bekonto kaydı alınır. Diğer kahramanlarda kontrol için `--bench --scene snare-colossus --size 962x542 --frames 96 --tilt 27 --shot out/net.png` kullan. `snare-` sonrasında `starboy`, `kumbaba`, `bekonto`, `scorch` veya `abaraku` da kullanılabilir. Kayıtlar gerçek düello komutlarıyla üretilir.

### Tek oyunculu test sahneleri

`--scene` seçeneğiyle doğrudan `kumbaba`, `scorch`, `abaraku`, `colossus`, `bekonto` veya `starboy` açılabilir. `--scene meadow` ormanı, `--scene wide` geniş açılı avluyu, `--scene breach` siperli Colossus antrenmanını açar.

```powershell
.\Harmony-Arena.exe --bench --scene starboy --ui keys --size 800x450 --frames 460 --shot out/starboy.png
.\Harmony-Arena.exe --bench --scene colossus --ui keys --size 800x450 --frames 280 --shot out/colossus.png
node art/tempo.mjs .\Harmony-Arena.exe --mobile
```

On kahramanın kesintisiz kaydı için `--bench --scene flow --frames 5000` kullan. Her kahramanın 500 karelik bölümü kendi başlangıç konumundan oynatılır. `art/tempo.mjs` kaydı 1600 × 900 olarak hazırlar. `--mobile` ile 800 × 450 boyutunda ikinci bir video üretir. Her iki kopyada da kahramanların başlangıçlarına bölüm işaretleri eklenir.

`--scene fault` ve `--scene inferno` aynı başlangıç konumunda iki R’yi tek başına gösterir. `measure-fault`, `measure-inferno`, `measure-run`, `measure-lava` ve `measure-mirage` sabit kamera ile karşılaştırma sahneleridir. Bu beş kaydın her birinde ilk komut 18. karede verilir.

`node art/compare.mjs --edit-only` komutu `out/tempo/result` altındaki eşleşen eski ve yeni kayıtları birleştirir. Tekrar çekim için her iki sürümün de aynı karşılaştırma sahnelerini desteklemesi gerekir. Önceki derlemenin yolunu `--baseline=dosya.exe` ile ver. `art/roster_fx.mjs` değişirse derlemeden önce `node art/roster_fx.mjs` komutuyla efekt katmanlarını güncelle.

`--bench` ile giriş kayıtlarını oynatmak için `kumbaba`, `skills` (Scorch), `abaraku`, `colossus`, `bekonto` ve `starboy` sahnelerini kullan. `impact` havada ölüm ve geri dönüşü, `breach` siperleri, `strafe` yürürken ve koşarken ateş etmeyi sınar. Video üretimi için Node.js ve FFmpeg gerekir.

### Model ve hareket kaynakları

- `art/sample_roster.py`, Unreal Editor 5.8 içinde Python ve Geometry Scripting ile okunan model, iskelet, doku, yetenek ve hareket verilerini `out/roster` altına yazar. Dosyaları yeniden örneklerken ilgili eski `.pose.json` kayıtlarını arşivle. Yalnızca güncel üç yumruğu almak için `-RosterPunchesOnly` seçeneği kullanılabilir.
- `node art/voxelize.mjs` hareketli kemiklerin ağırlıklarını ve dokuları kullanarak Abaraku, Colossus, Bekonto, Star Boy, Elder, ağaç devi, av köpekleri ve yedi savrulma animasyonu için hacimsel piksel katmanlarını üretir. `--punches`, `--hunter`, `--hounds` ve `--fall` seçenekleri ilgili grubu yeniler.
- `node art/roster_fx.mjs` yeni efektleri ve siperi, `node art/crest.mjs <HarmonyArena-dizini>` portreleri ve yetenek simgelerini üretir.
- Kumbaba ve Scorch’un mevcut piksel modelleri korundu. `art/sample_kumbaba.py`, `art/sample_combo.py` ve `art/sample_skills.py` eklem yollarını sağlar. Inferno Fist için `node art/fire_takes.mjs` ardından `node art/scorch.mjs --skills` çalışır. Kumbaba için `node art/scorch.mjs --kumbaba` ve `node art/sand_fx.mjs` kullanılır.
- [Saya](saya.md) için `--scene saya-bot` Arena’yı, `--scene saya-gates` Twin Gates’i, `--scene saya` antrenmanı açar. `node art/saya.mjs` hareketleri ve tüyü üretir. `node art/crest.mjs <HarmonyArena-dizini>` ilk yedi kahramanın görsellerini `art/saya_ui.png`, `art/varek_ui.png` ve `art/ghoul_ui.png` ile tek bir arayüz atlasında birleştirir.
- Saya’nın iskeleti, kıyafeti ve hareketleri `art/rig/` altında. Işık ve yüzey hesapları için diğer kahramanlarla aynı `art/surface.mjs` kodunu kullanır. `motion.json` koşu, sıçrama, havada tekme, savrulma ve kalkış için eklem yollarını içeriyor. Normal üretimde Unreal gerekmez. Kaynak hareketler değişirse `art/sample_roster.py` çıktılarından `node art/rig/extract.mjs` ile bu dosyayı yenile.
- `art/rig/fight.mjs` içindeki tekme zamanları `saya.rs` içindeki temaslarla eşleşir. `stride` tablosunda 16 adım evresi ve 4 ara poz var. Bu sayılar değişirse `stride.rs` ile birlikte güncelle. Saya’nın hareketlerini yeniledikten sonra `cargo test --release --locked --bin field rig_tests` ile boyları, ayak temaslarını ve geçişleri denetle.
- Elder ve ağaç devini ayrı yenilemek için Unreal Editor içinde `sample_roster.py` betiğini `-RosterElderOnly` ile çalıştır. Sonra `node art/voxelize.mjs --elder` ile hareketleri, `node art/elder_fx.mjs` ile bitkiler ve dalları üret. Koşu kaydının 10–24. kareleri tam bir adımı kapsar. İki modelde de adım evresi sahada alınan yola bağlıdır. `--bench --scene elder --frames 1280 --ui keys` ile yeteneklerin tamamını antrenmanda inceleyebilirsin.
- Tepki animasyonlarını kaynak projeden güncellemek için `sample_roster.py` betiğini `-RosterReactionsOnly` ile Unreal Editor içinde çalıştır. Ardından `node art/recoil.mjs` ve `node art/voxelize.mjs --reactions` komutları yönlü gövde eğrilerini ve yedi kalkış animasyonunu yeniler. Ağ, `art/roster_fx.mjs` içindeki ip, düğüm ve ağırlık katmanlarını oyun sırasında birleştirir.
- Ana projedeki eski varlık adları dışa aktarma betiklerinde korunur. Kullanıcıya görünen ad **Star Boy**. Kaynak Unreal projesine yalnızca görselleri baştan üretmek için ihtiyaç var.

## Önceki ölçümler

Bu bölüm hız ayarları ve instancing çalışmasında kaydedilen tarihsel karşılaştırmaları içerir. Çevrim içi bağlantı ölçümleri [multiplayer notlarında](multiplayer.md).

### Büyük saldırıların kare süresine etkisi

24 Aralık 2026’da RX 9070 XT üzerinde Vulkan ile 1600 × 900 çözünürlükte ve 22° sabit kamerada ölçtüm. Her sahne için üçer kez aynı 180 kareyi oynattım. Tablodaki değerler CPU ve GPU işlemleri tamamlanana kadar geçen ortalama süredir. Pencere açılışı ve görüntünün monitöre aktarılması ölçüme dahil değildir.

| Sahne | Önceki sürüm | Hız ayarı sonrası | Aynı hizada iki hedefe isabet |
|---|---:|---:|---|
| Colossus R | 0,547 ms | 0,659 ms | Her iki sürümde de iki hedef |
| Scorch R | 0,479 ms | 0,535 ms | Önce bir hedef, şimdi iki hedef |

İki sürümde de `--bench --scene measure-fault --size 1600x900 --ui keys --turn 0 --tilt 22` seçeneğini kullandım. Scorch için sahne adı `measure-inferno`. Altı kahramanın 3.000 karelik `flow` kaydında 1920 × 1080 çözünürlükte ve 33° eğimde ölçülen ortalama 0,694 ms, 99. yüzdelik değer 0,989 ms oldu.

### Geniş kamera performansı

`Harmony-Arena.exe --scene wide` ile 1:1 piksel ölçeğinde ve 22° eğimde başla. V ile eğimi değiştirebilirsin. − ve + tuşlarıyla piksel ölçeğini değiştir.

Orman haritasında Susuki ana dalına alınan `Scene::share_scenery` açık. Kamera dışındaki nesneler elendikten sonra aynı modeli ve renk seçeneğini kullanan sabit nesnelerin katmanları kare başına bir kez hazırlanır. GPU konumları ve dönüşleri alıp bu katmanları 16’lı gruplar halinde çizer. Rüzgâr ve etkileşim hesapları korunur. Yarı saydam ağaçlar, karakter, dinamik efektler ve antrenman hedefleri kendi çizim yollarını kullanır. Kod `vendor/susuki/src/render/stacks.rs` ve `vendor/susuki/src/shaders/stacks.wgsl` içinde.

24 Aralık 2026’da hareket güncellemesinden önce aynı çalıştırılabilir dosyayla iki pencere dışı ölçüm yapıldı. RX 9070 XT üzerinde 1600 × 900, 22° ve orman sahnesinin aynı 200 karesi kullanıldı. Son karede her iki yolda da 19.185 nesne ve 414.468 görünür kesit vardı. Sürelere uygulamanın açılışı dahil değildir.

| Ölçüm | Instancing kapalı | Instancing açık |
|---|---:|---:|
| İşlemcide çizim listesi hazırlama | 6,256 ms | 1,095 ms |
| Veriyi gönderme ve çizimi başlatma | 1,401 ms | 0,224 ms |
| GPU tamamlanana kadar geçen ortalama süre | 9,348 ms | 2,455 ms |
| Kare süresinin 99. yüzdelik değeri | 12,904 ms | 3,629 ms |

Eski ve yeni yolları aynı derlemede kıyaslamak için aşağıdaki PowerShell komutlarını kullan. `wide_profile` testi bitki ve ağaç sayılarını ayrı raporlar.

```powershell
cargo test --release --locked --bin field wide_profile -- --nocapture
$opts = '--bench','--scene','meadow','--size','1600x900','--tilt','22','--frames','200'
$previous = $env:SCORCH_LEGACY
try {
    foreach ($mode in 'instanced','legacy') {
        $env:SCORCH_LEGACY = if ($mode -eq 'legacy') { '1' } else { $null }
        Start-Process -FilePath '.\Harmony-Arena.exe' -ArgumentList $opts -Wait -WindowStyle Hidden -RedirectStandardOutput "out/forest-$mode.log"
        Get-Content "out/forest-$mode.log"
    }
} finally {
    $env:SCORCH_LEGACY = $previous
}
```

## Ayrı Scorch önizlemesi

[Susuki ekran görüntüsü](../preview/Scorch.png)

Scorch’un bekleme pozu ve iki saniyelik animasyon döngüsü. Karakteri Harmony Arena’daki Scorch kartı ile asalı tam boy çizimden hareketle yatay piksel katmanlarından yeniden modelledim. Kostümün arkası ve asanın tutuş açısı bu çalışma için yorumlandı. Bu uygulamada yalnızca bekleme pozu gösterilir.

### Windows’ta inceleme

Yerel derlemede `Scorch.exe` dosyasını aç. Karakter paketi ve sahne gölgelendiricisi uygulamaya gömülü.

| Tuş | İşlev |
|---|---|
| A / D veya sağ ve sol ok | Karakteri döndür |
| W / S veya yukarı ve aşağı ok | Kameranın eğimini ayarla |
| Q / E | 45° döndür |
| Boşluk | Otomatik dönüşü başlat veya durdur |
| C | Portre ve arena açısı arasında geç |
| J veya sol tık | Karakter animasyonunu duraklat veya sürdür |
| F veya sağ tık | Sahne ve düz arka plan arasında geç |
| Esc | Çık |

### Susuki paketi

`assets/scorch` dizininde `scorch-idle` kimlikli bir nesne var. 24 kare, saniyede 12 kare, kare başına 110 yatay kesit. Her kesitte +Y karakterin önüdür. Görsel efektler, asa ve beden aynı pakette. Sunum zemini ayrı olarak `src/kiln.wgsl` içinde.

Susuki ile başka bir sahnede kullanmak için `assets/scorch` dizinini bir paket olarak yükleyip `assets.def("scorch-idle")` ile nesneyi al. Alçak açılarda göz ve takı detaylarını korumak için önizleme `Object::roll = 0.0001` ile motorun kalın kesit çizimini etkinleştiriyor. Kendi çizim döngünü yazarsan `Scene::emit_with` ve `Renderer::set_extras` çağrılarını kullan. Susuki'nin `app` modülü bu çağrıları yapıyor. Avluda önizleme modelinin %56 ölçeğinde yeniden örneklenen katmanlar kullanılıyor.

### Önizlemeyi yeniden üretme

`vendor/susuki` klasöründe [güncel Susuki kaynakları](../vendor/susuki/UPSTREAM.md), Cargo.toml, motor belgeleri ve MIT lisansı var. Rust derlemesi için katmanlar hazır. Çizimi değiştirmek için Node.js 24 ile aşağıdaki ilk komutu çalıştır.

```powershell
node art/scorch.mjs
cargo test --release --locked
cargo build --release --locked
Copy-Item -LiteralPath target/release/scorch.exe -Destination Scorch.exe
```

`art/volume.mjs` yatay kesitleri, `art/scorch.mjs` anatomi, kostüm ve alev hareketlerini tanımlar. Derleme sırasında `build.rs` kesitleri Susuki'nin dosya paketine yazar. Paket dışarıdan da `--assets assets/scorch` ile yüklenebilir.

```powershell
cargo run --release --locked --bin scorch -- --bench --turn 14 --tilt 14 --frames 30 --shot-scale 5 --shot preview/Scorch.png
cargo run --release --locked --bin scorch -- --bench --scene spin --frames 600 --size 322x182 --turn 14 --tilt 14 --video out/tour.mkv
ffmpeg -i out/tour.mkv -vf "scale=1600:900:flags=neighbor:out_color_matrix=bt709,format=yuv420p" -c:v libx264 -crf 13 -colorspace bt709 -movflags +faststart -an preview/Scorch-360.mp4
```

Video kaydı için FFmpeg PATH üzerinde bulunmalı. Önizleme sessizdir.
