# Silver Storm

## Arena ve Twin Gates

Masaüstü uygulamasında veya tarayıcıda **Tab** ile haritayı, **Y** ile botu seç.
**Silver Storm** kartına tıkla veya **B** tuşuna bas. Twin Gates’te kartı
seçtikten sonra **3V3 BOTS** ile takım maçı da başlatabilirsin. Antrenmanda,
çevrim içi lobide, maç sırasında ve rövanşta da **B** ile seçim yapabilirsin.

Windows’ta Arena’da Colossus’a karşı başlamak için proje kökünde şu komutları çalıştır.

```powershell
cargo build --release --locked --bin field
.\target\release\field.exe --scene boran-bot
```

`AFOR-Boran.exe` de aynı maçı açar. **Enter** ile başla veya **0** ile
antrenmana geç. Antrenman için `--scene boran-arena`, Twin Gates’te botlara
karşı 1v1 için `--scene boran-gates`, 3v3 için `--scene siege-3v3-boran` kullan.

Masaüstü ve tarayıcı aynı ağ protokolünü kullanır. Her ikisinde de
Silver Storm’un kahraman kimliği **10**’dur. Aynı sürümdeki oyuncular
iki platformdan da aynı lobiye katılabilir.
Kodda, varlık dizinlerinde ve sahne adlarında `boran` adı korunur.

### E · Primal Grab

Önündeki rakip kahramana doğru **E** tuşuna bas.
Silver Storm öne bir adım atar ve yakaladığı rakibi sağ eliyle kaldırır.
Yakalama anından itibaren **1 saniye** içinde imleçle yön verip **sol tıkla**
veya tekrar **E** tuşuna bas. Sol tuşu zaten basılı tutuyorsan bırakıp yeniden
tıkla. Kaldırma sırasında da fırlatma komutu verebilirsin. Silver Storm, komutu
verdiğin andaki yöne fırlatır. Tutuş boyunca **WASD** ile normal koşu hızında
hareket et veya **Ctrl** tuşunu basılı tutarak yürü. Fırlatırken Silver Storm
ayaklarını sabitler. Süre dolarsa rakibi hasar vermeden yere bırakır.

Fırlatma 22 hasar verir. Hedef yolda başka bir rakibe çarparsa ikisi de
bir kez 16 ek hasar alır. Duvara çarpmak ek hasar vermez. İlk basışta
10 saniyelik bekleme süresi başlar. Antrenmanda iki kuklayı aynı hizaya
getirerek çarpışmayı deneyebilirsin.

Colossus'a karşı 270 karelik Arena kaydını yeniden oluşturmak için
`field.exe --bench --scene boran-grab --frames 270 --video grab.mkv --wav grab.wav`
komutunu kullan.

### Shift · Rampage

İmleci gitmek istediğin yöne getir ve **Shift** tuşuna bas.
WASD basılıyken de hücum yönü tuşa bastığın anda sabitlenir.
Silver Storm dört ayak üzerinde normal formda **600 birim**, ulti formunda **708 birim** ilerler.
Omzuyla çarptığı her rakibe koşu başına bir kez **18 hasar** verir ve
rakibi yana doğru **144 birim** (640 cm) savurur. Duvara çarparsa durur.
Omuzların isabet alanı %75 genişledi. Normal formda koşu çizgisinin her iki
yanında **80,5 birime** kadar uzanır. Bekleme süresi **8 saniyedir**.

Arena önizlemesi için `field.exe --bench --scene boran-rampage` komutunu kullan.

### Space · Storm Vault

**WASD** ile yön verip **Space** ile sıçra. Havadayken imleci inmek
istediğin yere götür ve **Space** tuşuna tekrar bas. İkinci sıçrayışın
hedefi o anda sabitlenir. Menzil Thunderclap ile aynıdır. Normal formda
**360**, ulti formunda **424,8 birim** ilerleyebilirsin. İnişte hasar
azaltma etkisi yoktur. Storm Vault **6 saniyede** yenilenirken normal
sıçramayı kullanabilirsin. Twin Gates’te ikinci sıçrayışı **Ctrl+Space** ile aç.

İki formda da 60 FPS’de `spring` klibinin 10. karesinde yerden kesilir,
46. karesinde inersin. Havada ikinci basışla `brace` klibine geçersin.
İki yumruk 30. karede yere değer. Toparlanma 44. karede tamamlanır.

### R · Wrath of the Storm

**R** ile dönüşürken hasar alırsın. Rakiplerin kontrol etkileri dönüşümü
kesemez. Patlama, normal formdaki War Cry ile aynı **360 birim** yarıçap
içinde her rakibe 35 hasar verir. Dönüşüm bittiğinde kontrol direnci sona
erer ve **12 saniyelik** ulti formu başlar.

- Normal saldırıyla bir kahramana doğrudan vurduğunda yıldırım, hedefin 200 birim
  yakınındaki başka bir rakip kahramana bir kez 6 hasar verir.
- **C ve E iki kat hızlı yenilenir.** Bu hızlanma daha önce kullandığın
  yeteneklerin kalan bekleme sürelerine de uygulanır. C ve E simgeleri,
  ulti bittikten sonra normal hızda geçecek süreyi de hesaba katar.
- R simgesi önce ulti formunun kalan süresini gösterir. Süre dolunca
  otomatik olarak normal forma dönersin ve **30 saniyelik bekleme süresi** başlar.

İki formdaki sıçrayışları ve ultinin sona erişini 1.140 karelik Arena
önizlemesinde görmek için `field.exe --bench --scene boran-brace --frames 1140` kullan.

## Animasyon stüdyosu

`--scene boran` yakın plan çalışması için ayrı bir sahne açar.
Aşağıdaki kamera ve hedef kontrolleri bu sahneye özeldir.
WASD ile dört ayak üzerinde koşulur. Ctrl basılıyken iki ayak üzerinde yürünür.
Hareket ederken Ctrl ile yürüyüş ve koşu arasında geçiş yapılır. Z ve X kamerayı
döndürür, V yakınlaştırır, Backspace başlangıç konumuna döndürür.

**LMB** veya **J** basılı tutulduğunda sağ yumruk, sol backhand ve iki elle
yere vuruş tekrarlanır. Tek tıklama bir vuruş yapar. Sonraki tıklama saldırı
sırasında sıraya alınabilir. Toparlanmanın ardından 0,36 saniye içinde
tıklanırsa kombo kaldığı yerden sürer. Fare yön verir. WASD ile vuruş
sırasında normal hızın %45'iyle hareket edilebilir.

| Sıra | Alan | İleri adım | Ana hasar | Diğer hedefler | Süre |
|---|---|---|---|---|---|
| 1 | 151,2 birim, 145° yay | 18 | 11 | %50 | 23 kare |
| 2 | 158,4 birim, 155° yay | 20 | 12 | %50 | 24 kare |
| 3 | 48 birim önde, 136,8 birim yarıçaplı daire | 12 | 17 | %70 | 31 kare |

60 FPS'de ilk iki saldırı 9–16. karelerde isabet eder. Son vuruş 15. karede
zemine değer ve etkisi o noktada kalır. Her hedef bir saldırıdan en fazla
bir kez hasar alır. Ulti formunda mesafeler gövdeyle birlikte %18 büyür.
Arena'da sağ yumruk ve sol ters vuruş rakibin gövdesini farklı yönlere
çevirir. Yere vuruşta hedefler darbenin merkezinden dışarı doğru silkelenir.
Bu 0,30 saniyelik tepki hareketi ve yetenek kullanımını kesmez.
Mor elektrik küresi kol gerilirken yumruğun etrafında oluşur ve eli izler.
Temas anında küre sıkışır, kısa yıldırımlar dışarı taşar. Son vuruşta
iki yumruk da yüklenir. Eller yere değince çatlaklardan elektrik yayılır,
taş ve toz kalkar.

**Sağ tık** ile Thunderclap fare yönünde kullanılır. Silver Storm 19. karede
avuçlarını çarpıştırır. Mor şok dalgası 120° koni içinde 0,3 saniyede
360 birim ilerler. Dalganın ulaştığı her hedef bir kez 20 hasar alır
ve 2 saniyeliğine %40 yavaşlar. Bekleme süresi 5 saniyedir.
**G** antrenman hedeflerinin sağa sola hareketini açıp kapatır.
Yavaşlayan hedefin can çubuğunun altında SLOWED ve kalan süre görünür.

**C** ile Primal Leap kullanılır. Tuşa basıldığı anda imlecin altındaki zemin
noktası seçilir. Uzak hedeflere doğru en fazla 702 birim sıçranır. **K** ile
geniş görüş açılıp kapatılır. Bu görünümde menzilin tamamı ekrana sığar.
Kalkıştan önce eller ve ayaklar zemine basar. 60 FPS'de 13. karede yerden
kesilen Silver Storm 45. karede iner. İniş noktasının 165 birim çevresindeki her
rakip bir kez 22 hasar alır ve 0,55 saniye havaya kalkar. Bekleme süresi
5,5 saniyedir. Ulti boyunca iki kat hızlı dolar. İki formda da aynı menzil ve yarıçap kullanılır.

**Q** ile War Cry kullanılır. Tuşa basıldığı anda 30 kalkan ve
yakındaki her canlı rakip kahraman için 15 ek kalkan kazanılır.
Algılama alanı Silver Storm’un etrafında bir dairedir. Yarıçapı Thunderclap
menziline eşittir. Normal formda 360, ulti formunda 424,8 birimdir.
Silver Storm göğsüne sağ, sol ve tekrar sağ yumruğuyla vurur. Kükreme anında
(60 FPS'de 42. kare) mor dalga yayılır. Kalkan tekrar dolmaz.
Kalkan 7 saniye sürer. Bekleme süresi 9 saniyedir.
Antrenman hedefleri rakip kahraman sayılır.
H ile kalkana 20 hasarlık test vuruşu yapılabilir. Y ile hedefler
kaldırıldığında tek başına kazanılan kalkan denenebilir.

Animasyon stüdyosunda **R** ile Wrath of the Storm formu açılır. Hareket sırasında tetiklenirse
Silver Storm önce adımını tamamlar. Dönüşüm 1,5 saniye sürer ve basılı tutulan
hareket tuşlarıyla otomatik olarak devam edilir. Yeniden R ile 0,8 saniyede
normal forma dönülür. Bu önizlemede formun süresi ve bekleme süresi yoktur.
Yeni gövde ölçeği ve adım uzunluğu %18 daha büyüktür.

Dönüşümün 32. karesinde gökten yıldırım düşer. 40. karede Silver Storm’un
merkezinden en fazla 360 birim uzaktaki her hedef bir kez 35 hasar alır.
Normal forma dönüş hasar vermez. Antrenman hedefleri 100 canla başlar.
Canı sıfıra düşen hedef 2,5 saniye sonra geri gelir. Y hedefleri kaldırır,
tekrar basıldığında Silver Storm’un o anki konumuna göre yeniden yerleştirir.
Her iki yönde de ilk sekiz kare aralığı on iki farklı bekleme pozundan
en yakınına göre seçilir. Ana klip dokuzuncu aralıkta kaldığı yerden sürer.

`--scene boran-storm` sahneyi doğrudan ulti formunda açar.
`--scene boran-forms` iki formu aynı ölçekte yan yana gösterir.

`--scene boran-compare` ile Colossus, Silver Storm ve Varek aynı ölçekte görülebilir.
Bu sahneler masaüstü sürümüne özeldir.

## Model ve hareketler

`body.mjs` ve `mane.mjs` gövdeyi, yüzü, yeleyi ve bileklikleri oluşturur.
`motion.mjs` omurga ve uzuv pozlarını, `chain.mjs` zincir hareketini hesaplar.
`bake.mjs`, Varek ile ortak çizim kodunu kullanarak her pozu yatay kesitler
halinde `assets/boran` dizinine yazar. Model veya hareketler değiştiğinde
oyunu derlemeden önce aşağıdaki komutları çalıştırın.

```powershell
node art/boran/bake.mjs
node art/boran/bake.mjs --fists
node art/boran/check.mjs
cargo test --release --locked --bin field boran
```

Sol tık, Thunderclap, Primal Leap, War Cry, Primal Grab, Rampage veya Storm Vault değiştiğinde
`node art/boran/bake.mjs --fists`
ile `assets/boran_fists` içindeki animasyonlar ve elektrik efektlerinin
izlediği el konumları yenilenir.
Tek bir yeteneği yenilemek için `--fists` ile birlikte War Cry için `--cry`,
Primal Grab için `--grab`, Rampage için `--rampage`, Storm Vault için `--brace` kullan.
`cry.mjs` göğüs vuruşlarını ve kükreme pozlarını üretir. `war-cry.pcm`
44,1 kHz tek kanallı, 16 bit işaretli little-endian kükreme sesidir.
`primal.mjs` oynanabilir sıçramayı, `leap.mjs` tanıtım videosundaki
uzun sıçramayı üretir.

Yalnızca ulti formunun görünümü değiştiğinde `node art/boran/bake.mjs --storm`
ile normal kareler korunarak üretim yapılabilir. `storm.mjs` dönüşümün
iskelet pozlarını, yelenin hareketini ve elektrikli yüzeyleri hesaplar.
`src/bin/field/boran/storm.rs` sahnede form geçişlerini yönetir.

Normal formda tam çevrim yürüyüşte 68, koşuda 132 arena birimidir. Bu değerler veya kare
sayıları değişirse `src/bin/field/boran/motion.rs` içindeki mesafe ve süreler
de güncellenmelidir. Durma ve hız değiştirme geçişlerinde her dosya grubunda
adımın dört ayrı evresi bulunur. Her evrenin iki uç pozu da saklanır.

## Görsel kontrol

FFmpeg erişilebilirken ilk komut 16 saniyelik normal form turunu, ikinci
komut ise dönüşüm hareketlerini içeren 20 saniyelik turu kaydeder.

```powershell
.\target\release\field.exe --scene boran --bench --frames 960 --size 962x542 --video boran.mkv
.\target\release\field.exe --scene boran-storm --bench --frames 1200 --size 962x542 --video boran-storm.mkv
.\target\release\field.exe --scene boran-blast --bench --frames 270 --size 1154x650 --video boran-blast.mkv --wav boran-blast.wav
.\target\release\field.exe --scene boran-combo --bench --frames 600 --size 1154x650 --video boran-combo.mkv --wav boran-combo.wav
.\target\release\field.exe --scene boran-clap --bench --frames 480 --size 1154x650 --video boran-clap.mkv --wav boran-clap.wav
.\target\release\field.exe --scene boran-leap --bench --frames 540 --size 1154x650 --video boran-leap.mkv --wav boran-leap.wav
.\target\release\field.exe --scene boran-cry --bench --frames 540 --size 1154x650 --video boran-cry.mkv --wav boran-cry.wav
```

Tek hareketi izlemek için `--bench` ile birlikte `--scene boran-idle`,
`--scene boran-walk` veya `--scene boran-run` kullanılabilir.
