# Master Ghoul

**N** ile Master Ghoul’u seç. Arena’da ve çevrimiçi maçlarda oynayabilirsin. İki koridorlu haritada beş botla oynamak için **Tab** ile **Twin Gates**’e geç, **GHOUL** kartına tıkla ve **3V3 BOTS**’a bas. Aynı takımdan yalnızca bir kişi Ghoul alabilir.

Doğrudan maç açmak için Arena’da `--scene ghoul-bot`, Twin Gates’te `--scene ghoul-gates` (1v1) veya `--scene siege-3v3-ghoul` (3v3) kullan.

![Master Ghoul ve Frostbone, Twin Gates 3v3 maçında üst koridorda](../preview/AFOR-Twin-Gates-3v3.png)

## Antrenman avlusu

Masaüstünde `--scene ghoul` ile Master Ghoul’u doğrudan antrenmanda aç. Rakiplerden birinin üzerine nişan alıp Q ile atla. İkisini birden vurmak için E ile aralarına nişan al.

![Avluda Death Wail her iki rakibi de sersemletiyor](../preview/AFOR-Master-Ghoul.png)

```sh
cargo run --release --locked --bin field -- --scene ghoul
```

WASD ile koş, Ctrl ile yürü. Fareyle nişan al. F ile takip kamerasını açıp kapat.

| Tuş | Hareket | Denenecek davranış |
| --- | --- | --- |
| Sol tık veya J | Rake | Pençeler 0,58 saniye arayla sırayla vurur. Her darbe 0,20 saniyede 17 hasar verir. İlk pençe 151,2 birimde 145°, ikincisi 158,4 birimde 155° tarar. Savururken hareket hızının %75’iyle kovalayabilirsin. Ayaklar hareket yönünü, pençeler saldırı yönünü takip eder. |
| Sağ tık | Frostbone | Frostbone’u çağırırsın. Seni takip eder ve vurduğun hedefe saldırır. Rakibe sağ tıklarsan onu ayrı olarak hedef alır, boş zemine sağ tıklarsan orayı korur. Ghoul’a sağ tıklarsan tekrar seni takip eder ve hedefini paylaşır. Ölürse 10 saniye sonra yeniden çağırabilirsin. |
| C | Black Grasp | İmlecin altında 110 birim yarıçaplı bir mühür açarsın. Menzili 450 birimdir. Rakipler alanın sınırını hemen görür. Mühür 0,35 saniye sonra kapanır, o anda alanda ve yere yakın olan rakiplere bir kez 15 temel hasar verir ve onları 1 saniye sabitler. Sabitlenen kahramanlar saldırmaya devam edebilir. Bekleme süresi 8 saniye. |
| Q | Pounce | İmlecin altındaki rakibe 360 birimden 0,22 saniyede atlar. İnişte 17 hasar verir ve rakibi 2 saniyeliğine %70 yavaşlatır. Hedef işaretliyse Frostbone da ek iniş hasarı vermeden atlayışa katılır. Başka bir rakibe veya nöbet noktasına gönderdiysen emrini sürdürür. Geçersiz hedef bekleme süresini başlatmaz. |
| E | Grave Swarm | İki sıra hâlinde yerden çıkan 14 küçük gulyabani, imleç yönünde 460 birim ilerler. Geçtikleri her hedefe bir kez 20 hasar, sonraki 1,35 saniyede üç kez 2 hasar verirler. Vurdukları her rakip kahraman için Frostbone 15 temel can kazanır. Bekleme süresi 9 saniye. |
| Shift | Shadow | 0,12 saniyede yere girer. Ardından 1,75 saniye boyunca hasar almaz ve %40 daha hızlı ilerler. Gölgesi hareket yönünü takip eder. 6 saniyelik bekleme süresi yerden çıkış animasyonu tamamlanınca başlar. |
| Space | Double Jump | İlk sıçrayış sırasında tekrar basınca bulunduğu yükseklikten sıçrar. |
| R | Death Wail | 0,35 saniye nefes alır, ardından 360 birim içindeki rakipleri 1,75 saniye sersemletir. Dört dalga toplam 35 hasar verir. Tuşa bastıktan 0,70 saniye sonra hareket edip saldırabilirsin. Kalan dalgalar ilk çığlığın konumunda devam eder. İlk dalgadan itibaren Frostbone’un saldırı hızı 4 saniyeliğine %40 artar. 36 saniyelik bekleme süresi ultiyi başlattığında işlemeye başlar. |

### Frostbone ve Hunt

Frostbone’un 200 temel canı ve 450 birim menzili var. 0,25 saniye hazırlanıp 1,2 saniyede bir 12 hasarlık mermi atar. Araya giren rakipler mermiyi durdurabilir. Twin Gates’te canı ve hasarı seninle aynı oranda artar.

Takibe dönmek için Ghoul’un üzerine veya ayaklarının 64 birim çevresindeki boş zemine sağ tıkla. Gövdenin hemen dışına tıklasan da komut geçerlidir. Bu ek alanda bir rakibe veya minyona doğrudan tıklarsan Frostbone ona saldırır.

Takip modunda son doğrudan isabetin önceliklidir. Pençen aynı anda birkaç rakibe değerse Frostbone nişan aldığın noktaya en yakın olanı seçer. İmleci başka yere taşıman veya Grave Swarm’ın süren hasarı bu seçimi değiştirmez. Geçerli bir hedefin yoksa Frostbone yakındaki düşmanlara kendisi saldırır.

Frostbone hayattayken rakip kahramana sağ tıklarsan **Hunt** onu 5 saniyeliğine işaretler. Bu hedefe doğru %15 hızlı ilerlersin. İkiniz de ona %15 fazla hasar verirsiniz. Yeni bir işaret için 8 saniye beklemen gerekir. Bu sırada Frostbone’a başka bir hedef verebilirsin. İlk hedefteki işaretin süresi ve yeri değişmez.

Frostbone’un başının üstündeki can çubuğu takımına yeşil, rakiplere kırmızı görünür. Kalan canını kendi portrenin yanında da görebilirsin. Hunt etkin olduğunda süre çubuğu azalır. Çubuk yeniden dolarken de Frostbone’a komut verebilirsin.

Aranızdaki mesafe 500 birimi aşarsa Frostbone saldırıyı veya nöbeti bırakıp sana döner. Dönüşte 150 birim yakınına gelene kadar yeni hedef aramaz. Ardından tekrar senin hedefini önceliklendirir. Twin Gates’te karşı kıyıya geçmek için köprüleri kullanır.

### Black Grasp

Twin Gates’te sağ tık ve C ayrı ayrı açılır. İlk seviyede C’yi seçersen Frostbone’u çağırmadan da kullanabilirsin. Hasar 1. seviyede 15, 7. seviyede 19,5 olur. Hunt işaretli hedefe 1. seviyede 17,25 hasar verir.

C’ye bastığın an mühür yerini alır. İmleci hareket ettirsen, koşsan veya saldırsan da mühür aynı noktada kalır. Mor halka merkeze ulaştığında pençeler kapanır. O ana kadar alandan çıkan rakip kurtulur. Kalkan hasarın tamamını emerse hedef sabitlenmez.

## Çekim ve test

İkinci çekim güncel antrenman modunu gösterir. Diğer üç çekim eski yeteneklerin animasyonlarını korur. İlkinde kamera hareket eder. Üçüncü çekim yürüyüş, koşu, dönüş ve duruşu 11 saniyelik sabit bir rotada gösterir. Dördüncü çekimde kamera önce Frostbone’un yürüyüşünü ve yumruğunu izler. Sonra bir Voidbone’un ilk çarpışmasını dört kat yavaşlatılmış olarak gösterir. Oyun sırasında bu yavaşlatma uygulanmaz. Video kaydı için FFmpeg gerekir.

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

Blender, Abyssal Ravager, Frostbone Behemoth ve Voidbone Reaper modellerini ortak eksenlere aktarır. `master.mjs` ve `minions.mjs` her karede eklem çevresindeki ağırlıklara göre yüzeyi hareket ettirir. `bake.mjs` bu pozları alttan yukarıya yatay dilimlere ayırır. Pençe, bilek, baş ve ayak konumları aynı pozdan hesaplanarak `tracks.json` dosyasına yazılır. Susuki 20 klipteki 668 pozu ve 108 geçiş pozunu bu dilimlerden oluşturur. `stride.mjs`, pençeler diz hizasının altına indiğinde de parmakları korumak için bu pozlardan 72 üst gövde ve 54 bacak karesi ayırır. Adımlar kat edilen mesafeyle ilerler. Dönüş ve yükseklik oyun sırasında uygulanır.

Yürüyüşte 66, koşuda 108 birimlik yol bir adım döngüsüne karşılık gelir. Göğüs yükü taşıyan ayağın üzerine kayarken omuzlar kalçanın tersine döner. Baş ve bilekler hareketi gecikmeli izler. Yere basan ayak tozu ve adım sesini tetikler. Başlangıç ve duruş için her iki yürüyüş biçiminde de döngünün 12 noktasına üçer ara poz eklendi. Tuş bırakılınca hareket hemen durur ve gövde son adımın ağırlığını üzerinden atar.

Frostbone adım atarken kalçanın ardından omuz ve baş alçalır. Yere basan ayak tozu kaldırır. Dururken son adımını tamamlar ve ağırlığını arka bacağa verip yumruğunu savurur. Eski çekimde darbe 0,50 saniyede iner. Güncel maçlarda buz mermisi 0,25 saniyede çıkar. Voidbone’lar ise kısa süre yere basıp iki ayaklarını birden keserek koşar. Çarpışma hesabı Colossus ile Elder’ın farklı gövde genişliklerini dikkate alır. Patlama, ses ve hasar aynı anda başlar.

Ghoul pençesini savururken ağırlığını bir bacaktan diğerine aktarır. Güncel Black Grasp’ta duruyorsa pençesiyle mührü gösterir. Eski çekimde iki pençesini de yere indirir. Homecoming’de pençe izleri ve gölgeler önceki karelerin yönünü ve yüksekliğini takip eder. Death Wail’in dört dalgası boğazdan çıkar ve gövdenin etrafına yayılır.

Ses bankası, 18 saniyelik özgün efekt kaydı (48 kHz, stereo, 16 bit PCM) ve AFOR’un mevcut efektlerini kullanır. Ham kayıt ve FBX arşivleri depoya dahil değildir.
