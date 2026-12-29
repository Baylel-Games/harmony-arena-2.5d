# AFOR RogueLike · Yankı Alayı

Susuki üzerinde çalışan, tek kişilik Windows oyunu. İlk bölge **Eski Yol**, tek koşuda geçilen on bölümden oluşuyor. Oyun açıldığında kahraman seçimi geliyor. **Düşmanlar** düğmesi sekiz hareketli modeli, saldırılarını ve karşı hamleleri gösteriyor.

## Oyna

Windows paketinde **AFOR RogueLike.exe** dosyasını aç. Bir portreye tıkla ve Enter'a bas. Hızlı açılış için `AFOR RogueLike.susuki` klasörünü uygulamanın yanında tut. Kaynak görseller çalıştırılabilir dosyaya da gömülü. Oyunun internete veya ayrı bir Susuki kurulumuna ihtiyacı yok.

Kaynak koddan başlamak için Windows'ta Git, Rust MSVC ve Visual Studio C++ derleme araçlarını kur. İlk derlemede Cargo bağımlılıkları indirir.

```powershell
git clone --branch RogueLike --single-branch https://github.com/Baylel-Games/harmony-arena-2.5d.git Afor_RogueLike
Set-Location Afor_RogueLike
cargo run --locked --release --bin field
```

![Scorch, Eski Yol'un son bölümünde Sada'nın saldırısından kaçarken](docs/gorseller/Sada.png)

[Kahraman seçimi](docs/gorseller/Kahramanlar.png) · [Düşman rehberi](docs/gorseller/Dusmanlar.png) · [Kontroller ve ilk koşu](docs/Oyna.txt) · [Düşmanların ilk taslağı](docs/konsept/Dusmanlar.md) · [Konsept görseli](docs/konsept/Yanki-Alayi.png)

| Tuş | Kahraman | Tuş | Kahraman |
| --- | --- | --- | --- |
| 1 | Kumbaba | 6 | Star Boy |
| 2 | Scorch | 7 | Elder |
| 3 | Abar'aku | 8 | Saya |
| 4 | Colossus | 9 | Varek |
| 5 | Bekonto | B | Silver Storm |

Master Ghoul ve Liora seçim dışında. Saya seçilebilir. Savaş sırasında kahraman değiştirmek için menüden yeni bir koşu başlatman gerekir.

- WASD ile hareket et. Fareyle nişan al. Sol ve sağ tıkla saldır.
- C, Q, E ve R kahramanın yeteneklerini, Shift ve Boşluk hareket becerilerini kullanır. Bekonto savaşta 1, 2 ve 3 ile ok türü değiştirir.
- Tab'a basılı tutmak zamanı durdurur. Sekiz yeteneğin ne yaptığını ve topladığın yankıları bu ekranda görebilirsin. Esc duraklatma menüsünü açar. M sesi açıp kapatır.

## Eski Yol

Her bölümde iki veya üç farklı tür var. İkinci ve üçüncü dalgalarda başlangıç konumları oyuncunun bulunduğu noktaya göre değişiyor. Beşinci ve onuncu bölümde takviyeler boss yarı cana düştüğünde geliyor.

| Bölüm | Adı | Düşmanlar | Dalga | Düşman sayısı |
| --- | --- | --- | ---: | ---: |
| 01 | İlk ıslık | Koçbaş, Çatalgaga | 2 | 4 |
| 02 | Kızıl dikiş | İplikçi, Koçbaş | 2 | 6 |
| 03 | Boş merkez | Tokmakçı, Çatalgaga, İplikçi | 2 | 6 |
| 04 | Taş nöbet | Koçbaş, Tokmakçı, Çatalgaga | 3 | 8 |
| 05 | Zilbaz | Zilbaz ve Çatalgaga | 2 | 2 |
| 06 | Mor gölge | Yas Güvesi, Kandilci, Koçbaş | 3 | 8 |
| 07 | Kırık ilmek | İplikçi, Çatalgaga, Yas Güvesi | 3 | 9 |
| 08 | Sönmeyen fitil | Tokmakçı, Yas Güvesi, Kandilci | 3 | 10 |
| 09 | Son muhafızlar | Koçbaş, İplikçi, Tokmakçı | 3 | 12 |
| 10 | Üçüncü çan | Sada ve iki Yas Güvesi | 2 | 3 |

Tabloda toplam 68 düşman var. Kandilci'nin geri kaldırdıklarını tekrar yenmek de sayaca eklenir. İplerin iğneleri öldürme sayısını artırmaz. İlk dört odada normal can ve hasar çarpanları düşük. Altıncı odadan itibaren bazı düşmanlar altın taç taşır ve ikinci bir saldırı kazanır.

Her 10. düşman bir yeşil küre bırakır. Küre, o andaki azami canın %10'unu iyileştirir ve fazlası taşmaz. Yakındaki küreler sana gelir. Son dalga bittiğinde kalanları kendiliğinden toplarsın. Zilbaz'dan sonra ortadaki çeşmeye yaklaş ve G'ye bas. Çeşme tam can verir ve bir sonraki seçimi açar.

[Zilbaz](docs/gorseller/Zilbaz.png) · [Çeşme](docs/gorseller/Cesme.png) · [İyileşme](docs/gorseller/Sifa.png) · [Elitler](docs/gorseller/Elitler.png) · [Star Boy ile 9. bölüm](docs/gorseller/Yildiz.png) · [Sada](docs/gorseller/Sada.png)

### Boss dövüşleri

- **Zilbaz** iki zil arasında gösterdiği şeridi kapatır. Yarı cana düştüğünde ilk şeride dik ikinci bir hat açılır. İlk darbeden sonra boşalan alana dönmek için 0,9 saniyen var. İki darbe de ıskalarsa Zilbaz 1,6 saniye açık verir.
- **Sada** taş avucuyla yere vurur ve dışarıya alçak bir dalga yollar. Mühür saldırısında A işaretini altın baklanın bir yanına bırak. 1,2 saniye sonra karşı tarafa B işaretini koy ve aradaki şeritten çık. İki ayrı mühür arasındaki şerit baklayı kırarsa Sada 2,2 saniye çöker ve %35 fazla hasar alır. Yarı canda diğer zincir açılır. Kırılmazsa B'den ek bir dalga çıkar.

### Koşu kararları

Dokuz geçişin her birinde üç farklı rastgele seçenekten birini alırsın. Seçim için kartlara tıkla veya 1, 2, 3 tuşlarını kullan. Biriken etkiler koşu sonuna kadar sürer. Can ve küre sayacı korunur. Her yeni bölümde beceriler hazır başlar. Kaybetmek, baştan başlamak veya kahraman seçimine dönmek koşuyu bitirir. Bu sürümde kayıt veya kalıcı karakter gelişimi yok.

| Yankı | Bir seviye ne kazandırır? |
| --- | --- |
| Keskin çelik | Vuruş hasarı +%12 |
| Kaya kalbi | Temel azami canın %10'u kadar ek can ve kapasite |
| Tunç zırh | Alınan hasar -%8 |
| Çatal şimşek | Her beşinci doğrudan isabette 22 ek hasar |
| Köz taşı | Düşen rakibin çevresine 16 hasar |
| İlk ışık | Bölüm başına bir ek darbeyi engeller |
| Dikenli taç | Can kaybettiren rakibe 20 karşı hasar |
| Can özü | Azami canın %28'i kadar anında iyileşme |

## Oyun testleri

On kahramanın her biri otomatik girişlerle Eski Yol'u tamamladı. Windows paketindeki Scorch koşusu [zafer ekranına](docs/gorseller/Zafer.png) ulaştı. 70 düşman yenildi, 7 küre düştü ve 7'si de toplandı.

Koşuya özel 15 testin tamamı geçti. Genel testlerde 1.047 test geçti ve 23 test atlandı. Bu sonuçlar oynanış akışını doğruluyor. Zorluk dengesi için oyuncu denemesi gerekiyor.

## Geliştirme

`RogueLike` dalı AFOR'un `79406d1` sürümünden ayrıldı. Motor, Susuki 0.3.0 sürümünün `1173718` tabanlı AFOR uyarlamasıdır. Ayrıntılar [motor notlarında](vendor/susuki/UPSTREAM.md) ve [lisansında](vendor/susuki/LICENSE).

- [Koşu, durumlar ve kontrol akışı](src/bin/field/roster/duel/rogue/mod.rs)
- [Kadro, bölümler, denge ve yankılar](src/bin/field/roster/duel/rogue/content.rs)
- [Düşman hareketleri](src/bin/field/roster/duel/rogue/actors.rs) ve [AFOR vuruş bağlantıları](src/bin/field/roster/duel/rogue/contact.rs)
- [3B katmanlı piksel model üreticisi](art/echo.mjs), [oyun içi efektler](src/bin/field/roster/duel/rogue/paint.rs) ve [zemin uyarıları](src/bin/field/roster/duel/rogue/floor.wgsl)
- [Ekranlar](src/bin/field/roster/duel/rogue/panel.rs), [deneme sahneleri](src/bin/field/roster/duel/rogue/demo.rs) ve [testler](src/bin/field/roster/duel/rogue/tests.rs)

Görseller hazır olarak `assets/echo` altında bulunur. Model değişikliklerini üretmek için proje kökünde `node art/echo.mjs` çalıştır. Hızlı açılış dosyalarını yeni görsellerle tekrar üretmek için paketi yenile.

Windows'ta ilk derlemeden sonra PowerShell ile dağıtım paketi oluşturabilirsin. Betik çevrimdışı çalışır. Eksik bağımlılıkları önceden `cargo fetch --locked` ile indir. Betik oyun testlerini çalıştırır, sürümü derler ve görünmez bir oyun penceresinde açılışı doğrular. Çıktı `out/Afor RogueLike` klasörüne gider.

```powershell
.\scripts\Build.ps1 -Test
```

Betik normalde PATH üzerindeki Cargo'yu kullanır. Taşınabilir Susuki kurulumunda Cargo PATH üzerinde yoksa `.susuki-toolchain` dosyasına `rustup` ve `cargo` dizinlerinin ortak üst dizininin tam yolunu tek satır halinde yazabilirsin. Bu yerel dosyayı Git izlemiyor.

Standart Cargo komutlarıyla da çalışılabilir.

```powershell
cargo run --offline --locked --release --bin field
cargo test --release --offline --locked --bin field rogue:: -- --include-ignored --test-threads=2
cargo test --release --offline --locked --bin field -- --test-threads=4
```

Tek bir bölümü görüntülemek ve giriş simülasyonuyla bir koşu oynatmak için aşağıdaki komutları kullan. Bu seçenekler normal oyunun kahraman ekranını değiştirmez. Simülasyon kahramanın konumunu, canını veya hasarını doğrudan değiştirmeden hareket ve yetenek girdileri üretir.

```powershell
.\target\release\field.exe --bench --scene echo-guide --frames 84 --shot out/guide.png --shot-scale 1
.\target\release\field.exe --bench --scene echo-5 --frames 110 --shot out/zilbaz.png --shot-scale 1
.\target\release\field.exe --bench --scene echo-run-Scorch --frames 12700 --shot out/scorch.png --shot-scale 1
```
