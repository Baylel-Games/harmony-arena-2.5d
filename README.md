# AFOR — Ancient Fighters of The Realm

[Tarayıcıda oyna](https://baylel.games/afor) · [Kontroller ve davetler](https://baylel.games/games/afor/)

AFOR, Harmony Arena 2.5D projesinin v0.7.1 sürümünü kullanır. Masaüstünde WebGPU, klavye ve fare gerekir. Tarayıcıda bağlantı iroh aktarıcısından geçer. F7 ile lobi aç, iki kişi için **SET 1V1** seç ve F7’ye tekrar basarak davet bağlantısını kopyala. Daveti yalnızca arkadaşlarınla paylaş. Arkadaşın bağlantıyı açabilir veya F8 ile lobi kodunu girebilir. Misafir Enter ile hazır olur, ardından kurucu Enter ile başlatır.

Antrenmanda ve maçlarda ışık, yağmur ve sis kendiliğinden değişir. Çevrim içi oyuncular aynı maç saatine göre aynı hava koşullarını görür. Hava durumu dövüşü etkilemez.

### Tarayıcı paketi

Rust stable, Node.js, Python 3 ve WebAssembly destekli Clang gerekir. Windows’ta LLVM varsayılan dizinden de bulunur. `wasm-bindgen-cli` sürümünü `Cargo.lock` ile eşleştir.

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
node art/web/build.mjs
python art/web/notices.py
node art/web/serve.mjs
```

`http://127.0.0.1:8787/` adresini aç. Yayın için `out/web` içeriğini HTTPS üzerinde aynı klasör yapısıyla sun. Tüm parçalar ve `pkg/snippets` gereklidir.

### Playgama paketi

[Playgama sürümü ve testleri](art/playgama/README.md) ayrı bir `out/playgama` klasörü kullanır. Bu sürümde F7 ile özel bir oda açılır, F8 ile sekiz karakterlik kod girilir. P menüyü açar. Odalar yalnızca Playgama sürümündeki oyuncuları bir araya getirir.

## Oyun

Baylel Games’in Susuki ile geliştirilen piksel arena oyunu. Dört arkadaş aynı kodla lobiye girip **Arena’da herkes herkese** veya **Twin Gates’te 2’ye 2** oynayabilir. İki haritada da çevrim içi 1’e 1 seçeneği var. Yedi kahramanı antrenmanda veya Twin Gates’te bota karşı deneyebilirsin.

[Hızlı başlangıç](art/windows/BASLA.txt) · [Kahramanlar ve kontroller](docs/oynanis.md) · [Twin Gates](docs/twin-gates.md) · [Çevrim içi oyun](docs/multiplayer.md)

![Twin Gates’in iki koridoru, üç köprüsü ve iki üssü](preview/Harmony-Arena-Twin-Gates.png)

## Arkadaşlarınla oyna

Herkes aynı **v0.7.1** sürümünü kullanmalı. `Harmony-Arena-Multiplayer.exe` veya `Harmony-Arena.exe` dosyasını aç. Eski lobilerle uyumlu olmadığı için yeni bir kod oluştur.

1. Kurucu ana ekranda **Tab** ile haritayı seçip **F7** ile lobi açar. Kod görününce **F7**’ye tekrar basıp 12 karakterlik kodu kopyalar. Kodu özel mesajla arkadaşlarına gönderir.
2. Arkadaşları ana ekranda **F8**’e basar. Kodu elle yazar veya **Ctrl+V** ile yapıştırıp **Enter**’a basar. Tireler isteğe bağlıdır. Her oyuncunun kartında P1–P4 arasında bir numara ve kendi ekranında **YOU** işareti görünür.
3. Kahramanını portresinden seç. İlk altı kahraman için **F1–F6**, Elder için **7** tuşunu da kullanabilirsin. Kurucu **Tab** ile lobi içinde haritayı değiştirebilir. Twin Gates’te **EAST** tarafındaki bir karta tıklayıp o oyuncuyu kendi takımına alabilir.
4. Misafirler **Enter** ile hazır olur. Gerekli sayıda oyuncu hazır olunca kurucu **Enter** ile maçı başlatır. Harita veya takımlar değişirse yeniden onay verin. Kahramanını değiştiren misafirin de tekrar hazır olması gerekir.

![Dört arkadaşın özel Twin Gates lobisi](preview/Harmony-Arena-Lobby.png)

| Mod | Oyuncular | Nasıl kazanılır? |
|---|---|---|
| Arena FFA | 3 veya 4 kişi, herkes herkese | Kurucu üç kişi hazırken **Enter** ile başlayabilir veya dördüncüyü bekleyebilir. Son hayatta kalan raundu alır. 75 saniye dolarsa kalan can oranı en yüksek oyuncu kazanır. İki raund kazanan maçı alır. |
| Twin Gates 2v2 | 2 kişilik 2 takım | Bir koridorda üç kuleyi yıkıp rakip core’u kır. Takım arkadaşına zarar veremezsin. Düşen kahraman 12 saniye sonra yeniden doğar. |
| 1v1 | Kurucu ve 1 arkadaş | Kurucu **SET 1V1**’i seçer. Haritanın aynı kazanma koşulları geçerlidir. Serbest arenaya **3-4 FFA**, Twin Gates 2v2’ye **4 PLAYERS** ile dönülür. |

Sonuç ekranında **F1–F6** veya **7** ile kahramanını seç. Herkes **Backspace** ile onaylayınca rövanş başlar. Kurucu maçta **F8** veya **Esc** menüsündeki **LOBBY** düğmesiyle grubu aynı lobiye döndürebilir. **F9** lobiden çıkar. Bir misafir ayrılırsa maç sona erer ve kalanlar lobiye döner. Boş yere aynı kodla tekrar girilebilir. Kurucu çıkınca lobi kapanır.

Lobi kurmak ve katılmak için internet bağlantısı ve iroh ağına erişim gerekir. **DIRECT** kurucu ile doğrudan bağlantıyı, **RELAY** sunucu üzerinden aktarmayı gösterir. **MS** tahmini gidiş dönüş süresidir. Kurucu en yüksek gecikmeyi görür. Kurucu tek başına hareketsiz beklerse lobi 30 dakika sonra kapanır.

## Bota karşı ilk maç

1. **Tab** ile Twin Gates’e geç. **Y** veya **BOT** düğmesiyle rakibini belirle. Kendi kartına tıkla veya **1–7** ile maçı başlat. Oklarla gezip Enter’a da basabilirsin.
2. Sol tık ve normal zıplama hazır. İlk yeteneğini alttaki **+** işaretli simgelerden seç. **Ctrl** ile yetenek tuşuna birlikte de basabilirsin. XP her oyuncuya ayrı yazılır. 550 birim yakınında ölen rakip minyondan 8 XP, son vuruşu yaparsan toplam 12 XP alırsın. 7 seviyenin her biri bir puan verir. 4. seviyeden itibaren **R** seçilebilir.
3. **WASD** ile koş, fareyle nişan al. Minyonlarının yanında ilerle. Bir koridorun üç kulesini sırayla yıktığında rakibin core’u savunmasız kalır. Core’u yok eden kazanır.
4. Her dalgada bir minyonun taşıdığı yeşil küreyi alıp kendini ve yakınındaki takım arkadaşını iyileştir. Köprü başlarındaki dört kamptan birini temizlediğinde iki muhafız senin tarafında koridora katılır.
5. **U** ile taktik haritayı aç. Küçük ve büyük haritada yalnızca takımının gördüğü rakipler ve minyonlar görünür. Kuleleri ve sıradaki hedefi takip et. Maç sürerken tekrar U’ya basarak oyuna dön. **F9** seçim ekranına döndürür.

Twin Gates’te düştüğünde **12 saniye** sonra üssünde yeniden doğarsın. Beklerken de çatışırken de **F1–F6** veya **7** ile kahramanını değiştirebilirsin. Aynı tuşlar Arena’da da çalışır. Kalan can oranı, konum ve yeteneklerin bekleme süreleri korunur.

**Esc** ile ses menüsünü aç. Ana ses, müzik ve efektleri ayrı ayrı ayarlayabilir, **Test SFX** ile seçili kahramanın Q sesini dinleyebilirsin. Maç sırasında aynı menüdeki portreler kahraman değiştirir. Menü bot maçını ve antrenmanı duraklatır. İnternet maçı devam eder.

**Arena** sekmesinde bir kahraman seçersen antrenman başlar. **Y** karşı ateşi açar. **0** ile seçim ekranına dönersin. **F10** oyun içi tanıtımı açar. Antrenman, bot maçı ve tanıtım çevrimdışı çalışır.

![Twin Gates’te koridor mücadelesi](preview/Harmony-Arena-Siege.png)

## Kahramanları dinle ve dene

Seçim ekranında kartların altındaki **yetenek simgelerine tıkla**. Maç açılmadan o yeteneğin çıkış sesini dinlersin. Aynı simgeye tekrar tıklayarak varyasyonları karşılaştırabilirsin.

- **Kumbaba** ve **Colossus** ile üçlü yakın dövüş kombosunu tamamla. Son darbede ses ve vuruş vurgusu değişir.
- **Scorch** ile koşarken alev topu at. **Star Boy** ile Q’ya basıp sağ tıkı basılı tut. Yükselişi, havada beklemeyi ve atışı ayrı ayrı duyabilirsin.
- **Bekonto** ile 1–3 tuşlarını kullanarak ok tipini değiştir. C ile köpekleri yolla, ardından Q ile ağ at. **Abar’aku** ile boşluk açıp sağ tıkla patlat.
- **[Elder](docs/oynanis.md#elder)** için **7**’ye bas. **Q** ile küçük bir Treant çağır. Sağ tıkla duvar ör, sağ tuşu basılı tutup dalları tek tek fırlat. **E** ile sarmaşığı farenle yönlendir. Bir rakip kahraman yakalarsan yanına çıkarsın. Iskalarsan tekrar **E** ile sarmaşığın ucuna gidebilirsin.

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
| Susuki | [v0.2.0 · 4b40e35 ve yerel uyarlamalar](vendor/susuki/UPSTREAM.md), [motor lisansı](vendor/susuki/LICENSE) |

[Çekim, varlık üretimi ve performans notları](docs/gelistirme.md) · [Gecikme ölçümü ve internet testleri](docs/multiplayer.md)
