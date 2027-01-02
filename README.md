# AFOR — Ancient Fighters of The Realm

[Tarayıcıda oyna](https://baylel.games/afor) · [Kontroller ve davetler](https://baylel.games/games/afor/)

Bu kılavuz depodaki masaüstü ve tarayıcı sürümlerini anlatır. Her iki sürümde de aynı on iki kahraman var. Çevrim içi oyun için herkes aynı platformu ve sürümü kullanmalı. Canlı site henüz bu güncellemeyi içermeyebilir.

Tarayıcıda oynamak için WebGPU destekli bir masaüstü tarayıcısı, klavye ve fare gerekir. **Find match** ile Arena’da 1’e 1 veya Twin Gates’te 2’ye 2 ve 3’e 3 maç ara. **Profile** ekranında misafir olarak oyna veya [Baylel ID](services/matchmaking/BAYLEL-ID.md) ile Discord üzerinden giriş yapıp ilerlemeni bağla. Adını kaydet. **Choose mode** ekranında **Create party** ile grup kur veya **Join party** ile arkadaşının kodunu gir. Grup aynı takımda oynar. Twin Gates’te en az iki kişi varsa 20 saniye sonra boş yerleri botlar doldurur. [Eşleştirme ve oyuncu seviyesi](docs/multiplayer.md)

Antrenmanda ve maçlarda ışık, yağmur ve sis kendiliğinden değişir. Çevrim içi oyuncular aynı maç saatine göre aynı hava koşullarını görür. Hava durumu dövüşü etkilemez.

### Kahraman seçimi

Seçim ekranında **1–9** tuşları sırasıyla Kumbaba, Scorch, Abar’aku, Colossus, Bekonto, Star Boy, Elder, [Saya](docs/saya.md) ve [Varek](docs/oynanis.md#varek) karakterlerini seçer. Lobide ve maçta ilk altı kahraman için **F1–F6**, Elder için **7**, Saya için **8**, Varek için **9**, [Master Ghoul](docs/ghoul.md) için **N**, [Silver Storm](docs/oynanis.md#silver-storm) için **B**, [Liora](docs/liora.md) için **L** kullan.

Seçim ekranı **Varek** ile açılır. Antrenman için `--scene varek`, Arena’da Colossus’a karşı oynamak için `--scene varek-bot`, Twin Gates için `--scene varek-gates` kullan.

**Silver Storm** masaüstünde ve tarayıcıda Arena, Twin Gates ve antrenmanda oynanabilir. Masaüstü lobisinde de **B** ile seçebilirsin.

Windows’ta `AFOR-Boran.exe` ile Colossus’a karşı bir Arena maçı açabilirsin. `AFOR.exe` ile doğrudan antrenman için `--scene boran-arena`, Twin Gates’te 1v1 için `--scene boran-gates`, 3v3 için `--scene siege-3v3-boran` kullan. [Animasyonlar ve sahne komutları](art/boran/README.md)

Saya’yı Colossus’a karşı denemek için `cargo run --release --locked --bin field -- --scene saya-bot` komutunu çalıştır. Twin Gates için `--scene saya-gates`, antrenman için `--scene saya` kullan.

### Tarayıcı paketi

Rust stable, Node.js, Python 3 ve WebAssembly destekli Clang gerekir. Windows’ta LLVM varsayılan dizinden de bulunur. `wasm-bindgen-cli` sürümünü `Cargo.lock` ile eşleştir.

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
node art/web/build.mjs
python art/web/notices.py
node art/web/serve.mjs
```

`http://127.0.0.1:8080/` adresini aç. Çevrim içi oyun için [eşleştirme servisini](services/matchmaking/README.md) ayrı bir terminalde 8787 numaralı bağlantı noktasında çalıştır. Yayın için `out/web` içeriğini HTTPS üzerinde aynı klasör yapısıyla sun. Tüm parçalar ve `pkg/snippets` gereklidir.

`build.mjs`, `bake-atlas` aracını derleme makinesinde çalıştırarak doku atlaslarını önceden hazırlar. `target/afor-prepared` içindeki ara dosyaları yayımlama. `pkg/parts.json` ile aynı derlemeden gelen `art.*.bin` parçalarını `application/octet-stream` olarak sun. Bu parçaları oyun kendisi açtığı için sunucuda `Content-Encoding: gzip` başlığı ekleme. Yükleme çubuğu indirme ve doku hazırlığını izler, ilk kare hazır olduğunda %100’e ulaşır.

## Oyun

Baylel Games’in Susuki ile geliştirilen piksel arena oyunu. Masaüstü sürümünde aynı kodla lobiye girip **Arena’da üç veya dört kişi herkes herkese**, iki koridorlu **Twin Gates’te 2’ye 2 veya 3’e 3** oynayabilirsiniz. İki haritada da çevrim içi 1’e 1 seçeneği var. Kahramanları antrenmanda ve iki haritada da bota karşı deneyebilirsin.

Maçta **Tab** tuşunu basılı tutarak oyuncuların ve takımların öldürme ve ölüm sayılarını görebilirsin. Tabloyu sabitlemek için ekrandaki **Tab** düğmesine tıkla. Kamera başlangıçta kahramanını takip eder. **F** ile serbest kameraya geçebilirsin. Ölüyken her iki modda da ekran kenarına giderek veya orta fare tuşuyla sürükleyerek haritayı gezebilirsin.

[Hızlı başlangıç](art/windows/BASLA.txt) · [Kahramanlar ve kontroller](docs/oynanis.md) · [Twin Gates](docs/twin-gates.md) · [Çevrim içi oyun](docs/multiplayer.md)

![Twin Gates’in iki koridoru, üç köprüsü ve iki üssü](preview/Harmony-Arena-Twin-Gates.png)

## Masaüstünde arkadaşlarınla oyna

Çevrim içi maç için herkes aynı yerel sürümü kullanmalı. Kurucu oyunu açtıktan sonra yeni bir lobi oluşturup kodu paylaşmalı. Önceki sürümlerin davetleri geçersizdir.

1. Kurucu ana ekranda **Tab** ile haritayı seçip **F7** ile lobi açar. Kod görününce **F7**’ye tekrar basıp 12 karakterlik kodu kopyalar. Kodu özel mesajla arkadaşlarına gönderir.
2. Arkadaşları ana ekranda **F8**’e basar. Kodu elle yazar veya **Ctrl+V** ile yapıştırıp **Enter**’a basar. Tireler isteğe bağlıdır. Her oyuncunun kartında P1–P6 arasında bir numara ve kendi ekranında **YOU** işareti görünür.
3. Kahramanını portresinden seç. Kurucu **Tab** ile haritayı değiştirebilir. Arena en fazla dört kişilik olduğundan beşinci oyuncu katılmadan önce Twin Gates’e geçin. **EAST** kartlarına tıklayarak takım arkadaşlarını seç. Aynı takımda herkes farklı bir kahraman seçer. Rakip takımlar aynı kahramanı kullanabilir.
4. Misafirler **Enter** ile hazır olur. Gerekli sayıda oyuncu hazır olunca kurucu **Enter** ile maçı başlatır. Harita veya takımlar değişirse yeniden onay verin. Kahramanını değiştiren misafirin de tekrar hazır olması gerekir.

![Dört arkadaşın özel Twin Gates lobisi](preview/Harmony-Arena-Lobby.png)

| Mod | Oyuncular | Nasıl kazanılır? |
|---|---|---|
| Arena FFA | 3 veya 4 kişi, herkes herkese | Kurucu üç kişi hazırken **Enter** ile başlayabilir veya dördüncüyü bekleyebilir. Son hayatta kalan raundu alır. 75 saniye dolarsa kalan can oranı en yüksek oyuncu kazanır. İki raund kazanan maçı alır. |
| Twin Gates 2v2 veya 3v3 | 4 veya 6 kişi | Dört kişi hazırken 2v2 başlatabilir veya altıncı oyuncuyu bekleyip 3v3 oynayabilirsiniz. Bir koridorda üç kuleyi yıkıp rakip core’u kır. Takım arkadaşlarına zarar veremezsin. |
| 1v1 | Kurucu ve 1 arkadaş | Kurucu **SET 1V1**’i seçer. Haritanın aynı kazanma koşulları geçerlidir. Serbest arenaya **3-4 FFA**, Twin Gates grup moduna **2V2 / 3V3** ile dönülür. |

Sonuç ekranında **F1–F6**, **7–9**, **N**, **B** veya **L** ile kahramanını seç. Herkes **Backspace** ile onaylayınca rövanş başlar. Kurucu maçta **F8** veya **Esc** menüsündeki **LOBBY** düğmesiyle grubu aynı lobiye döndürebilir. **F9** lobiden çıkar. Bir misafir ayrılırsa maç sona erer ve kalanlar lobiye döner. Boş yere aynı kodla tekrar girilebilir. Kurucu çıkınca lobi kapanır.

Lobi kurmak ve katılmak için internet bağlantısı ve iroh ağına erişim gerekir. **DIRECT** kurucu ile doğrudan bağlantıyı, **RELAY** sunucu üzerinden aktarmayı gösterir. **MS** tahmini gidiş dönüş süresidir. Kurucu en yüksek gecikmeyi görür. Kurucu tek başına hareketsiz beklerse lobi 30 dakika sonra kapanır.

## Bota karşı ilk maç

Tarayıcıda **Twin Gates → Solo vs bots** yolunu izle, kahramanını seç ve **2v2 bots** düğmesine bas. Bir bot takım arkadaşın ve iki bot rakibin olur. Maç hemen başlar. Aynı ekranda 1v1 ve 3v3 de oynayabilirsin. Masaüstünde Twin Gates sekmesinden **2V2 BOTS** düğmesini kullan. Bot maçları çevrim içi profil seviyesini artırmaz.

**3v3** için **Tab** ile Twin Gates’e geç. Fareyi kahramanın üzerine getir. Karta tıklayarak veya yön tuşlarıyla seçimini sabitleyebilirsin. **Y** ile ilk rakibi belirle. **3V3 BOTS** düğmesi iki takım arkadaşı ve üç rakiple maçı başlatır. Doğrudan maça girmek için Scorch ile `AFOR.exe --scene siege-3v3`, Master Ghoul ile `AFOR.exe --scene siege-3v3-ghoul` kullan.

1. **1v1** için Twin Gates’te **Y** veya **BOT** düğmesiyle rakibini belirle. Kendi kartını seçip **1V1 BOT** düğmesine veya **Enter**’a bas. **1–9**, **N**, **B** veya **L** ile doğrudan 1v1 başlatabilirsin.
2. Sol tık ve normal zıplama hazır. İlk yeteneğini alttaki **+** işaretli simgelerden seç. **Ctrl** ile yetenek tuşuna birlikte de basabilirsin. XP her oyuncuya ayrı yazılır. 550 birim yakınında ölen rakip minyondan 8 XP, son vuruşu yaparsan toplam 12 XP alırsın. İlk yedi seviyede birer yetenek puanı kazanırsın. **R** 4. seviyede açılabilir. 7’den sonra her 330 XP’de bir seviye alırsın. Azami can, normal saldırı ve yetenek hasarı, kalkan ve iyileştirme her seviyede temel değer üzerinden artar. 2–7. seviyelerde artış %5, 8. seviyeden itibaren %12,5 olur.
3. **WASD** ile koş, fareyle nişan al. Minyonlarının yanında ilerle. Bir koridorda yıktığın rakip kuleler o koridordaki sonraki dalgalarına sırayla bir kılıçlı, bir okçu ve bir mega minyon ekler. Üçüncü kule düşünce rakip core’a hasar verebilirsin. Üst ve alt girişlerdeki iki üs kulesine dikkat et. Core’u yok eden kazanır.
4. Her dalgada bir minyonun taşıdığı yeşil küreyi alıp kendini ve yakınındaki takım arkadaşını iyileştir. Köprü başlarındaki dört **Bruiser** kampından ön safta savaşan muhafızlar kazanabilirsin. Dış kenarlardaki dört **Siege** kampı, kuleleri uzaktan vuran mancınıklar gönderir. Minyonlar ve kamp birlikleri her dakika temel can ve hasarlarının %3’ü kadar güçlenir.
5. Canın azalınca dış veya iç kulenin arkasındaki dost çeşmeye yaklaş ve **G**’ye bas. 10 saniyede azami canının %40’ını geri alırsın. Daha hızlı iyileşmek için doğduğun alana dön.
6. Mini haritada ve taktik haritada **mavi çerçeve** senin takımını, **kırmızı çerçeve** rakipleri gösterir. Kendi portreni **altın işaretten** tanıyabilirsin. Rakip kahramanlar ve minyonlar takımının görüşünden çıktığında iki haritadan da kaybolur. **U** ile taktik haritayı açıp kuleleri ve sıradaki hedefi takip et. Maç sürerken tekrar **U**’ya basarak oyuna dön. **F9** seçim ekranına döndürür.

Twin Gates’te yeniden doğma süresi **12 saniyeden** başlar. Düştüğün ana kadar maçta geçen her tam dakika bu süreye 1 saniye ekler. Beklerken de çatışırken de **F1–F6**, **7–9**, **N**, **B** veya **L** ile kahramanını değiştirebilirsin. Aynı tuşlar Arena’da da çalışır. Kalan can oranı, konum ve yeteneklerin bekleme süreleri korunur.

Bir yeteneğin simgesinin üzerine gelerek menzilini, bekleme süresini ve etkilerini görebilirsin. Twin Gates’te hasar ve kalkan değerleri seviyenle birlikte güncellenir.

**Esc → Controls** sekmesinde **C, Q, E, R ve Shift** için [kullanım şeklini](docs/oynanis.md#yetenek-kontrolleri) seç. **Global** tüm kahramanları kapsar. Bir portre seçerek yalnızca o kahramanın tercihlerini değiştirebilirsin.

**Esc → Audio** sekmesinde ana ses, müzik ve efektleri ayrı ayrı ayarlayabilir, **Test SFX** ile seçili kahramanın Q sesini dinleyebilirsin. Maç sırasında **Audio** sekmesindeki portreler kahraman değiştirir. Menü bot maçını ve antrenmanı duraklatır. İnternet maçı devam eder.

**Arena** seçim ekranında **Y** ile bot rakibini değiştir ve kahraman kartına tıkla. **0** ile botsuz antrenmanı seçebilirsin. Antrenman sırasında **Y** mankenlerin karşı ateşini açar, **0** seçim ekranına döndürür. **F10** oyun içi tanıtımı açar. Antrenman, bot maçı ve tanıtım çevrimdışı çalışır.

![Twin Gates’te koridor mücadelesi](preview/Harmony-Arena-Siege.png)

## Kahramanları dinle ve dene

Seçim ekranında kartların altındaki **yetenek simgelerine tıkla**. Maç açılmadan o yeteneğin çıkış sesini dinlersin. Aynı simgeye tekrar tıklayarak varyasyonları karşılaştırabilirsin.

- **Kumbaba** ve **Colossus** ile üçlü yakın dövüş kombosunu tamamla. Son darbede ses ve vuruş vurgusu değişir.
- **[Scorch](docs/oynanis.md#scorch)** ile hareket ederken sol tıkı basılı tut. Yerde ateş ederken normal hızının %65’iyle ilerler, her isabette 16 hasar verirsin. **Star Boy** ile Q’ya basıp sağ tıkı basılı tut. Yükselişi, havada beklemeyi ve atışı ayrı ayrı duyabilirsin.
- **[Bekonto](docs/oynanis.md#bekonto)** ile 1–3 tuşlarını kullanarak ok tipini değiştir. C ile köpekleri yolla, ardından Q ile ağ at. **E** ile merkez kapanı en fazla 277,875 birim uzağa yerleştir. Diğer altı kapan merkezden 126,4 birim uzağa kurulur.
- **Abar’aku** ile boşluk açıp sağ tıkla patlat.
- **[Elder](docs/oynanis.md#elder)** için **7**’ye bas. **Q** ile iki küçük Treant çağır. Sağ tıkla duvar ör, sağ tuşu basılı tutup dalları tek tek fırlat. **E** ile sarmaşığı farenle yönlendir. Rakip kahramanı yakaladığında isabet noktasına gitmek için **1,5 saniye içinde E’ye tekrar bas**. Basmazsan bulunduğun yerde kalır, yürümeye ve saldırmaya devam edebilirsin. Iskalarsan tekrar **E** ile sarmaşığın ucuna gidebilirsin.
- **[Saya](docs/saya.md)** için **8**’e bas. **Q** ile yükselip havada sol tıkla rakibin üstüne dal. Her sekmede başka bir hedef seç. Rakip duvara yakınsa **R** ile yakalayıp fareyi duvara çevir.
- **[Master Ghoul](docs/ghoul.md)** için **N**’ye bas. Sağ tıkla Frostbone’u çağır, **C** ile avını işaretle. **Q** ile rakibe atlayıp onu yavaşlat, **E** ile imleç yönüne bir gulyabani sürüsü gönder. Yakına girip **R** ile rakipleri sersemlet. **Shift** ile gölgeye girip uzaklaşabilirsin.
- **[Silver Storm](docs/oynanis.md#silver-storm)** için **B**’ye bas. **C** ile rakiplerin arasına atla, **Q** ile kalkan kazan. Havada ikinci kez **Boşluk** tuşuna basarak imlece doğru sıçra. **R** ile başlayan 12 saniyelik ulti formunda C ve E iki kat hızlı yenilenir. Form bitince 30 saniyelik bekleme süresi başlar.
- **[Varek](docs/oynanis.md#varek)** için **9**’a bas. Sol tuşu basılı tutarak 335,65 birim menzilli kırbacı üç kez savur. İlk iki savuruş ilk değdiği rakibe sırasıyla 14 ve 16 hasar verir. Üçüncü savuruş önündeki düşmanların her birine 24 hasar verir. Vururken normal hızının %45’iyle yürüyebilirsin.
  - **Sağ tık** ile Whipnado’yu başlat. 3 saniye boyunca tam hızda hareket eder ve **%25 daha az hasar** alırsın. Kırbacın 240 birim içindeki rakiplere vuruş başına 11, altı isabette **66 hasar** verir. Tekrar sağ tıklayarak ya da bir atılma hakkın varsa **Shift** ile dönüşü erken bitirebilirsin. Bekleme süresi 8 saniye.
  - **C** ile 396 birim içindeki rakibe nişan alıp ileri atıl. Gümüş Kazık hedefe kilitlenmez. Rakibin merkezi nişan çizgisinin en fazla 75 birim sağında veya solunda olmalı. Kazık rakibi saldırı yönünde 50 birim iter ve **0,8 saniye sersemletir**. Yalnızca ileri atılırken dokunulmazsın. İsabetten sonraki geri taklada hasar alabilirsin. Bekleme süresi 6 saniye.
    - Kazıkla yapı dışındaki bir hedefin canını azaltırsan **45 puanlık kalkan** kazanırsın. Yeni isabet kalkanı 45 puana yeniler, kalan puanlar birikmez.
  - **Q** ile hedefe kutsal haç indir.
  - Yerde veya havada **E** ile üç şişe fırlat. Orta şişe imlecin olduğu noktaya, en fazla 486,72 birim uzağa düşer. Yerdeki su 3 saniyede toplam 45 hasar verir ve rakibi %40 yavaşlatır. Şişeler havaya çıktığında **yeniden sol tıkla** ve ileriye 36 hasar veren bir alev dalgası gönder.
  - **R** ile Kıyamet Çanı’nı çal. İlk vuruş düşmanları işaretler. İkinci çanda işaretler yere sabitlenir. 0,35 saniye sonra o noktalara kutsal ışık iner.
  - **Boşluk** ile zıpla. Havada tekrar basınca Vault ile dikey sıçrarsın. Yere indiğinde Vault için **4 saniyelik** bekleme başlar. Bu sürede normal zıplayabilirsin. Havada normal saldırılarını ve tüm yeteneklerini kullanabilirsin. **Shift** ile yerde veya havada 262,5 birim atıl. İki hakkın var. Her 4,5 saniyede bir hak geri gelir.
- **[Liora](docs/liora.md)** için **L**’ye bas. **C** ile hedefi bağla ve sol tıkla rüzgâr atışlarını sektir. **Shift** ile sıçrayıp ineceğin yeri fareyle seç.

![Bekonto’nun av köpekleri ve Abar’aku’nun etrafında kapanan ağ](preview/Harmony-Arena-Bekonto.png)

## Kaynaktan çalıştırma

Windows x64 üzerinde Rust stable MSVC, Visual Studio C++ derleme araçları ve Windows SDK ile test edildi. Gerekli Susuki kaynakları, PNG katmanları, portreler, efektler ve sesler depoda. İlk Cargo derlemesi bağımlılıkları indirir. Oyun derlenirken Unreal Editor, Git LFS veya başka bir depo gerekmez.

```powershell
git clone https://github.com/Baylel-Games/harmony-arena-2.5d.git
Set-Location harmony-arena-2.5d
cargo test --release --locked --no-fail-fast
cargo run --release --locked --bin field
```

`field` ana oyun ve varsayılan çalıştırma hedefidir. `cargo run --release --locked --bin scorch` ayrı Scorch model önizlemesini açar. Windows paketini testleri ve lisanslarıyla oluşturmak için Python 3 ile `python art/windows/package.py` çalıştır. ZIP `out/lobby` altına yazılır.

| Çalışma alanı | Giriş noktası |
|---|---|
| Lobi kodu, oyuncular ve ağ bağlantısı | [net.rs](src/bin/field/net.rs), [lobby.rs](src/bin/field/net/lobby.rs), [oyuncu ve takım seçimi](src/bin/field/net/lobby/state.rs) |
| Maç, girdi tahmini ve yeniden simülasyon | [duel.rs](src/bin/field/roster/duel.rs), [sync.rs](src/bin/field/roster/duel/sync.rs), [session.rs](src/bin/field/roster/duel/session.rs) |
| XP, kamp ele geçirme ve iyileştirme küreleri | [progression.rs](src/bin/field/roster/progression.rs), [jungle.rs](src/bin/field/roster/duel/siege/jungle.rs), [globes.rs](src/bin/field/roster/duel/siege/globes.rs) |
| İki koridor, minyonlar, kuleler, bot ve harita | [siege.rs](src/bin/field/roster/duel/siege.rs), [siege](src/bin/field/roster/duel/siege), [görsel kaynaklar](art/siege.mjs) |
| Oyun içi ses ve görsel vurgular | [sfx.rs](src/bin/field/roster/duel/sfx.rs), [ses katmanları](src/bin/field/roster/duel/sfx/patches.rs), [accents.rs](src/bin/field/roster/accents.rs) |
| Darbe, savrulma ve toparlanma | [strike.rs](src/bin/field/strike.rs), [impact.rs](src/bin/field/roster/impact.rs), [testler](src/bin/field/roster/duel/impact_tests.rs) |
| Bekonto’nun ağı | [web.rs](src/bin/field/roster/bekonto/web.rs), [tekrarlanabilir sahne](src/bin/field/roster/duel/snare.rs) |
| Kahramanlar, VFX ve sinematik | [roster](src/bin/field/roster), [art](art), [reel](src/bin/field/roster/duel/reel) |
| Susuki | [v0.3.0 · 1173718 ve yerel uyarlamalar](vendor/susuki/UPSTREAM.md), [motor lisansı](vendor/susuki/LICENSE) |

[Çekim, varlık üretimi ve performans notları](docs/gelistirme.md) · [Gecikme ölçümü ve internet testleri](docs/multiplayer.md)
