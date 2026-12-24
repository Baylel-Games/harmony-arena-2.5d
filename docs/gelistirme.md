# Derleme, çekim ve görsel kaynaklar

[Başlangıç](../README.md) · [Multiplayer](multiplayer.md) · [Oynanış](oynanis.md)

## Kaynak ve uyarlama

Harmony Arena ana dalının 24 Aralık 2026 tarihli `97e601a` sürümü esas alındı. Bu sürüm Colossus’un yeni yumruk ilerleyişini ve siper kırma davranışını içerir. Oyuncu kameraya göre hareket eder. 3B nişan ve havadaki hareketler için Susuki’de zemin izdüşümü, yükseklik işareti ve yakın hedefleri çerçeveleyen kamera kullanılır. Avlunun ölçeğine uyması için bazı menziller, hızlar, çarpışma hacimleri ve efektler uyarlanmıştır.

Ölçekler `src/bin/field/tempo.rs` içinde. 3B oyundaki bir metre, karakter adımlarında 40 birim, uzun menzilli saldırılarda 22,5 birim, kalıcı alanlarda 16 birim ve eğimli hava hareketlerinde 14 birim olarak ele alındı. Bu sayede hızlı atılımlarda hedefi, zemini ve karakteri birlikte izlemek mümkün. Önceden istenen %30 hız artışı Kumbaba ve Scorch’un ilgili hareketlerinde, Mirage ve Lava Wave’de korunuyor. Oyun 120 Hz’de hesaplanıyor. Tempo ve karşılaştırma videoları 60 FPS ve gerçek hızda. Tanıtımda bazı anlar ağır çekimde gösterilir.

Antrenmanda mankenler toplam hasarı ve durum etkilerini gösterir. Can sıfıra inince karakter aldığı darbenin yönünde savrulur ve üç saniye sonra geri döner. Antrenman siperi yalnızca avluda kullanılabilir. Çevrimiçi maçta vuruşlar diğer oyuncunun konumunu, yüksekliğini, kalkanını ve durum etkilerini kullanır.

## Susuki

[Susuki v0.2.0](https://github.com/Baylel-Games/susuki/tree/4b40e352591ca3d91838be70042d02cac02f7b17) sürümünü `4b40e35` commit’inden kullanıyoruz. Hareketli bir nesnenin iki tarafındaki sabit nesneler artık sıraları korunarak ayrı gruplarda çiziliyor. Bir karede en çok 256 grup oluşturuluyor. Işık gölgelendiricisi nesnenin kapattığı piksellerde zemin rengini hesaplamıyor. [Yerel uyarlamalar](../vendor/susuki/UPSTREAM.md) ve [sinematik API](../vendor/susuki/docs/cinematics.md) motorun yanındadır.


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

### Windows paketini oluşturma

Proje dizininde Python 3 ve Rust ile aşağıdaki komutu çalıştır. Betik paylaşılacak oyunu ayrı bir klasörde derler, MSVC çalışma zamanını oyuna bağlar, yerel dosya yollarını kaldırır ve otomatik testleri çalıştırır. Oyun, Türkçe başlangıç kılavuzu ve lisanslar birlikte paketlenir. Paylaşmadan önce ZIP içindeki dosyalar denetlenir.

~~~powershell
python art/windows/package.py
~~~

### Tanıtım ve kısa çekim

**F10** oyunda tanıtımı açar. **Space** atlar, **M** sesi açar veya kapatır. Geçici müzik ve efektler proje için Sound ile üretildi. Gömülü sesler `assets/trailer` içinde. Betiklerde Node.js 24 ve PATH üzerindeki FFmpeg kullanılır.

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

Altı kahramanın kesintisiz kaydı için `--bench --scene flow` kullan. Her kahramanın 500 karelik bölümü kendi başlangıç konumundan oynatılır. `art/tempo.mjs` kaydı 1600 × 900 olarak hazırlar. `--mobile` ile 800 × 450 boyutunda ikinci bir video üretir. Her iki kopyada da kahramanların başlangıçlarına bölüm işaretleri eklenir.

`--scene fault` ve `--scene inferno` aynı başlangıç konumunda iki R’yi tek başına gösterir. `measure-fault`, `measure-inferno`, `measure-run`, `measure-lava` ve `measure-mirage` sabit kamera ile karşılaştırma sahneleridir. Bu beş kaydın her birinde ilk komut 18. karede verilir.

`node art/compare.mjs --edit-only` komutu `out/tempo/result` altındaki eşleşen eski ve yeni kayıtları birleştirir. Tekrar çekim için her iki sürümün de aynı karşılaştırma sahnelerini desteklemesi gerekir. Önceki derlemenin yolunu `--baseline=dosya.exe` ile ver. `art/roster_fx.mjs` değişirse derlemeden önce `node art/roster_fx.mjs` komutuyla efekt katmanlarını güncelle.

`--bench` ile giriş kayıtlarını oynatmak için `kumbaba`, `skills` (Scorch), `abaraku`, `colossus`, `bekonto` ve `starboy` sahnelerini kullan. `impact` havada ölüm ve geri dönüşü, `breach` siperleri, `strafe` yürürken ve koşarken ateş etmeyi sınar. Video üretimi için Node.js ve FFmpeg gerekir.

### Model ve hareket kaynakları

- `art/sample_roster.py`, Unreal Editor 5.8 içinde Python ve Geometry Scripting ile okunan model, iskelet, doku, yetenek ve hareket verilerini `out/roster` altına yazar. Dosyaları yeniden örneklerken ilgili eski `.pose.json` kayıtlarını arşivle. Yalnızca güncel üç yumruğu almak için `-RosterPunchesOnly` seçeneği kullanılabilir.
- `node art/voxelize.mjs` hareketli kemiklerin ağırlıklarını ve dokuları kullanarak Abaraku, Colossus, Bekonto, Star Boy, av köpekleri ve altı savrulma animasyonu için hacimsel piksel katmanlarını üretir. `--punches`, `--hunter`, `--hounds` ve `--fall` seçenekleri ilgili grubu yeniler.
- `node art/roster_fx.mjs` yeni efektleri ve siperi, `node art/crest.mjs <HarmonyArena-dizini>` portreleri ve yetenek simgelerini üretir.
- Kumbaba ve Scorch’un mevcut piksel modelleri korundu. `art/sample_kumbaba.py`, `art/sample_combo.py` ve `art/sample_skills.py` eklem yollarını sağlar. Inferno Fist için `node art/fire_takes.mjs` ardından `node art/scorch.mjs --skills` çalışır. Kumbaba için `node art/scorch.mjs --kumbaba` ve `node art/sand_fx.mjs` kullanılır.
- Tepki animasyonlarını kaynak projeden güncellemek için `sample_roster.py` betiğini `-RosterReactionsOnly` ile Unreal Editor içinde çalıştır. Ardından `node art/recoil.mjs` ve `node art/voxelize.mjs --reactions` komutları yönlü gövde eğrilerini ve altı kalkış animasyonunu yeniler. Ağ, `art/roster_fx.mjs` içindeki ip, düğüm ve ağırlık katmanlarını oyun sırasında birleştirir.
- Ana projedeki eski varlık adları dışa aktarma betiklerinde korunur. Kullanıcıya görünen ad **Star Boy**. Kaynak Unreal projesine yalnızca görselleri baştan üretmek için ihtiyaç var.

## Önceki ölçümler

Bu bölüm hız ayarları ve instancing çalışmasında kaydedilen tarihsel karşılaştırmaları içerir. v0.2.0’ın güncel çevrimiçi ölçümleri [multiplayer notlarında](multiplayer.md).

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
