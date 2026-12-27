# Master Ghoul

**N** ile Master Ghoul’u seç. Arena’da ve çevrimiçi maçlarda oynayabilirsin. İki koridorlu haritada beş botla oynamak için **Tab** ile **Twin Gates**’e geç, **GHOUL** kartına tıkla ve **3V3 BOTS**’a bas. Aynı takımdan yalnızca bir kişi Ghoul alabilir.

Doğrudan maç açmak için Arena’da `--scene ghoul-bot`, Twin Gates’te `--scene ghoul-gates` (1v1) veya `--scene siege-3v3-ghoul` (3v3) kullan.

![Master Ghoul ve Frostbone, Twin Gates 3v3 maçında üst koridorda](../preview/AFOR-Twin-Gates-3v3.png)

## Antrenman avlusu

Masaüstünde `--scene ghoul` ayrı bir antrenman avlusu açar. Colossus ile Elder yan yana durur. İkisine birden vurmak için ortaya yaklaş ve aralarına nişan al. Y ile karşı saldırıları açabilirsin. İki rakip de yerinde kalır, yere işaret koyar ve o noktaya saldırır. Köklenmiş rakip saldırabilir, sersemlemiş rakip saldırısını keser.

![Avluda Death Wail her iki rakibi de sersemletiyor](../preview/AFOR-Master-Ghoul.png)

```sh
cargo run --release --locked --features ghoul --bin field -- --scene ghoul
```

WASD ile koş, Ctrl ile yürü. Fareyle nişan al. V yakın çekime geçer, Z ve X kamerayı çevirir. Backspace antrenmanı sıfırlar, M sesi açar veya kapatır. Esc ile çıkabilirsin.

| Tuş | Hareket | Denenecek davranış |
| --- | --- | --- |
| Sol tık veya J | Rake | Basılı tutunca sol ve sağ pençe sırayla büyür. Her savuruş 110 birim içinde 150° tarar. Pençe 0,29 saniye sonra hedefe değer ve 17 hasar verir. |
| Sağ tık | Call / Recall | 200 canlı Frostbone’u çağırır. Yeniden çağırınca canı ve saldırı bekleme süresi korunur. Ölürse 12 saniye sonra geri gelebilir. |
| C | Hunt | Tuşa bastığın anda imlece en yakın canlı rakibi seçer. Frostbone gerekirse diğer rakibin etrafından dolaşır. İşaret dört saniye sürer ve ilk pençe isabetine beş ek hasar verir (toplam 22). Hedef ölürse işaret ve kalan bonus silinir. |
| Q | Black Grasp | Yerde ilerleyen karanlık 0,45 saniye sonra 68 birim içindeki rakipleri 1,1 saniye kökler. |
| E | Homecoming | Ghoul havalanıp döner. 280 birim ötedeki on Voidbone merkeze koşar. Her biri ilk temas ettiği canlı rakibin yanında anında patlar. Her rakip ilk üç patlamadan 12’şer hasar alır. |
| Shift | Shadow | Yere girdikten sonra bir saniye boyunca hasar almaz ve %25 daha hızlı ilerler. |
| Space | Double Jump | İlk sıçrayış sırasında tekrar basınca bulunduğu yükseklikten sıçrar. |
| R | Death Wail | 0,6 saniye nefes alır, ardından 180 birim içindeki rakipleri 1,65 saniye sersemletir. Dört dalganın her biri dört hasar verir. |

## Çekim ve test

Dört çekim de aynı antrenman kodunu kullanır. İlkinde kamera hareket eder, ikincisinde normal oyun arayüzü görünür. Üçüncü çekim yürüyüş, koşu, dönüş ve duruşu 11 saniyelik sabit bir rotada gösterir. Dördüncü çekimde kamera önce Frostbone’un yürüyüşünü ve yumruğunu izler. Sonra bir Voidbone’un ilk çarpışmasını dört kat yavaşlatılmış olarak gösterir. Oyun sırasında bu yavaşlatma uygulanmaz. Video kaydı için FFmpeg gerekir.

```sh
cargo test --release --locked --features ghoul --bin field
cargo run --release --locked --features ghoul --bin field -- --bench --scene ghoul-film --frames 1380 --size 962x542 --video ghoul.mkv --wav ghoul.wav
cargo run --release --locked --features ghoul --bin field -- --bench --scene ghoul --frames 1380 --size 962x542 --video practice.mkv --wav practice.wav
cargo run --release --locked --features ghoul --bin field -- --bench --scene ghoul-motion --frames 660 --size 962x542 --video motion.mkv --wav motion.wav
cargo run --release --locked --features ghoul --bin field -- --bench --scene ghoul-creatures --frames 795 --size 962x542 --video creatures.mkv --wav creatures.wav
```

Antrenman avlusu varsayılan masaüstü derlemesinde açık ve kendi doku atlasını kullanıyor. Maçlarda Ghoul diğer kahramanlarla aynı atlası kullanıyor. Hareketsiz hedeflerle yapılan bu test, hareketli bir rakibin kökten kaçışını veya takım dengesini ölçmez.

## Görsel kaynaklar

Derleme için gerekli dilimler ve ses bankası depoda. Kaynakları yeniden üretmek için üç Meshy arşivini ayrı klasörlere aç. Her klasörde aynı adı taşıyan FBX ile 2048 × 2048 renk dokusu olmalı. Aşağıdaki komutları depo kökünde Blender, FFmpeg ve Node.js 22.2 veya üzeriyle çalıştırabilirsin.

```sh
GHOUL_SOURCE=/path/to/unpacked blender -b --factory-startup --disable-autoexec --python-exit-code 1 -P art/ghoul/extract.py
node art/ghoul/bake.mjs
node art/ghoul/ui.cjs --stamp
node art/ghoul/sound.mjs /path/to/ghoul-effects.wav
```

Blender, Abyssal Ravager, Frostbone Behemoth ve Voidbone Reaper modellerini ortak eksenlere aktarır. `master.mjs` ve `minions.mjs` her karede eklem çevresindeki ağırlıklara göre yüzeyi hareket ettirir. `bake.mjs` bu pozları alttan yukarıya yatay dilimlere ayırır. Pençe, bilek, baş ve ayak konumları aynı pozdan hesaplanarak `tracks.json` dosyasına yazılır. Susuki 20 klipteki 668 pozu ve 108 geçiş pozunu bu dilimlerden oluşturur. Dönüş ve yükseklik oyun sırasında uygulanır.

Yürüyüşte 66, koşuda 108 birimlik yol bir adım döngüsüne karşılık gelir. Göğüs yükü taşıyan ayağın üzerine kayarken omuzlar kalçanın tersine döner. Baş ve bilekler hareketi gecikmeli izler. Yere basan ayak tozu ve adım sesini tetikler. Başlangıç ve duruş için her iki yürüyüş biçiminde de döngünün 12 noktasına üçer ara poz eklendi. Tuş bırakılınca hareket hemen durur ve gövde son adımın ağırlığını üzerinden atar.

Frostbone adım atarken kalçanın ardından omuz ve baş alçalır. Yere basan ayak tozu kaldırır. Dururken son adımını tamamlar ve ağırlığını arka bacağa verip yumruğunu savurur. Darbe 0,50 saniyede iner. Voidbone’lar ise kısa süre yere basıp iki ayaklarını birden keserek koşar. Çarpışma hesabı Colossus ile Elder’ın farklı gövde genişliklerini dikkate alır. Patlama, ses ve hasar aynı anda başlar.

Ghoul pençesini savururken ağırlığını bir bacaktan diğerine aktarır. Black Grasp’ta iki pençesini de yere indirir. Homecoming’de pençe izleri ve gölgeler önceki karelerin yönünü ve yüksekliğini takip eder. Death Wail’in dört dalgası boğazdan çıkar ve gövdenin etrafına yayılır.

Ses bankası, 18 saniyelik özgün efekt kaydı (48 kHz, stereo, 16 bit PCM) ve AFOR’un mevcut efektlerini kullanır. Ham kayıt ve FBX arşivleri depoya dahil değildir.
