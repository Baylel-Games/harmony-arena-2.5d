> Bu dosya ilk tasarım taslağıdır. Oynanabilir sürümün güncel kadrosu ve bölüm akışı için [oyun rehberine](../../README.md) bak.

# AFOR Roguelike | Yankı Alayı

**Düşman taslağı 0.1** · Altı normal düşman, altı elit çeşidi, bir mini boss ve bir boss. Tek oyunculu ilk deneme için hazırlandı. İsimler ve hikâye öneri. Sayıları güncellenmiş Susuki’de oynayarak sınayacağız.

![Yankı Alayı için sekiz piksel sanat konsepti](Yanki-Alayi.png)

> Varek, Kıyamet Çanı’nı iki kez çaldı. Üçüncü ses taş yolun altından geldi.

Twin Gates’in eski yolunu koruyan taşlar, bu kez başka bir çağrıya cevap veriyor. Her birinin çıkardığı sesi silahından tanıyoruz. Oyuncu ses kapalıyken de boynuzun eğilmesinden, gaganın açılmasından veya ipin gerilmesinden sıradaki hamleyi anlayabilmeli.

**Ana fikir** · Bir düşmanın saldırısını diğerine karşı kullan. Koçbaş önüne kurulan ipe takılıp devrilsin. Bu numarayı öğrenen oyuncu, sonunda Sada’ya kendi zincirini kırdırabilsin.

## 01 · Koçbaş | Hücum

Sırtında yosunlu bir kemer taşı, başında iki kıvrık boynuz var. Nişan alırken ön ayaklarıyla yeri kazar.

**Boynuz Darbesi** · Boynuzlarını indirir. Yerde iki iz belirir. Yönü o anda sabitlenir ve 0,8 sn sonra izlerin arasından ileri atılır. İlk çarpışmada durur.

**Karşı hamle** · Yana çık. Arkanda bir düşman varsa ikisi de 1,2 sn sendeler. Gergin ipe çarparsa ip kopar ve Koçbaş devrilir. Boşa koşarsa 0,9 sn diz çöker.

**Elit / Ters Nal** · Arka ayaklarında ikinci bir çift küçük boynuz taşır. Iskalarsa 0,8 sn sonra aynı yoldan geriye hücum eder. Bir şeye çarparsa dönüş iptal olur.

## 02 · Çatalgaga | Menzilli atıcı

İnce bacaklı, kırmızı sorguçlu bir taş balıkçıl. İki pirinç gaga ucu açılırken ayrı perdeden ıslık çalar.

**Çifte Islık** · Seni tam ortasına alan iki paralel çizgi belirir. Yönü sabitler ve 0,9 sn sonra her çizgiden bir mermi yollar. İki atışın arasında bir kahramanın rahatça geçebileceği boşluk kalır.

**Karşı hamle** · Ortada kalıp gagaya doğru ilerle. Atıştan sonra 1 sn boyunca başını eğer. Kumbaba sağ tıkla, Liora Q ile mermileri geri gönderebilir.

**Elit / Son Nota** · Alnında üçüncü bir uç vardır. İlk yaylımdan sonra ortadaki boşluğu işaretler ve 0,8 sn sonra oraya tek atış yapar. İlk iki çizgiden biri artık güvenlidir.

## 03 · İplikçi | Hareketi kısıtlar

Sırtında iki kırmızı makara, ön ayaklarında uzun iğneler taşır. İğneler batınca ip sarkar. Makaralar döndükçe ip gerilir.

**Kızıl Dikiş** · Yoluna iki iğne diker. Duruyorsan ipi seninle kendi arasına enlemesine kurar. İp 1 sn sonra gerilir ve 2,4 sn bilek hizasında kalır. Yerde geçeni bir kez kesip kopar. Seni durdurmaz.

**Karşı hamle** · Üstünden zıpla veya bir iğneyi tek vuruşla sök. Koçbaş yaklaşırken ipi sağlam bırakmak daha iyi olabilir. Aynı İplikçi bir seferde tek ip kurar.

**Elit / Çapraz Dikiş** · Sırtında çapraz iki makara vardır. İlk ip süresi dolana dek sağlam kalırsa eski hattı dik kesen bir ip daha kurar. Hazırlık yine 1 sn sürer.

## 04 · Tokmakçı | Yakın dövüş

Omzunda kendi boyunda bir çan tokmağı taşır. Vuruştan önce tokmağı dik kaldırır ve altındaki oyuk aydınlanır.

**Boş Merkez** · 1,1 sn sonra yere vurur. Ayaklarının çevresinde güvenli bir boşluk bırakan alçak halka dışarı yayılır. Dalga, yoluna çıkan İplikçi iğnelerini söker.

**Karşı hamle** · Hazırlıkta yanına sokul veya dalganın üstünden zıpla. Tokmağı yerden çekmesi 1,3 sn sürer. Merkezdeysen bu sürenin tamamında vurabilirsin.

**Elit / Geri Çınlama** · Tokmakta iki pirinç kuşak bulunur. Halka dış sınırda 0,9 sn bekler ve içeri döner. Merkez iki geçişte de güvenlidir.

## 05 · Yas Güvesi | Pusu

Mor kanatlarının üzerindeki iki göz aynı anda kapanır. Oyuncunun ayaklarında kelebek biçiminde bir gölge kalır.

**Son İz** · Gözler kapandığı anda konumunu kaydeder. 0,85 sn sonra o noktaya dalar. Yerdeki gölge seni takip etmez. Güve dalışa hazırlanırken de vurulabilir.

**Karşı hamle** · Gölgeden çık, yere çakıldığında geri dön. Kanatlarını 1,1 sn açamaz. Dalışı Kandilci’nin üstüne çekersen yanan feneri söner.

**Elit / Çift Göz** · Kanat gözleri sırayla kapanır. İlk dalıştan sonra ikinci bir gölge bırakır. Her iki noktanın da ayrı uyarısı vardır. İkinci inişte 1,6 sn yerde kalır.

## 06 · Kandilci | Destek

Kendisinden büyük bir fener taşıyan küçük bir nöbetçi. Düşen bir müttefikine yaklaşınca fenerden kalıntıya üç kıvılcım akar.

**Can Fitili** · Üçüncü kıvılcım 2,4 sn sonunda ulaşırsa bir normal düşmanı %35 canla kaldırır. Her düşman için savaş boyunca tek deneme vardır. İlk kıvılcım bu hakkı tüketir. Kandilciler, elitler ve boss’lar dirilemez.

**Karşı hamle** · Hazırlıkta Kandilci’ye bir doğrudan vuruş yap veya Güve’yi üstüne indir. Fener söner. Kaldıracak kimse yoksa kısa bir koniyi 0,8 sn gösterip alev püskürtür.

**Elit / İkiz Fitil** · Fenerin iki camı yanar. İki ayrı kalıntıya aynı anda kıvılcım gönderir. Kandilci’ye tek isabet iki bağı da keser.

## 07 · Zilbaz | Mini boss

Altın maskeli, iki elinde kalkan boyunda ziller taşıyan bir dansçı. Kırmızı kuşakları, zillerin kapanacağı doğrultuda gerilir.

**Kapan** · Zillerini iki yana açar. Aradaki şeridi 0,9 sn gösterip zilleri birbirine vurur. Şeride dik koşarak kaç. Ziller kapanınca şerit tekrar güvenli olur.

**Aksak Ritim** · Canı yarıya indiğinde ikinci bir vuruş ekler. İlkine dik ikinci şerit önce kesik çizgilerle görünür. İlk vuruştan 0,9 sn sonra kapanır. İki şeridin dışına çapraz koşabilir veya ilk şeridin boşalan koluna dönebilirsin.

**Açık verdiği an** · Serinin tamamı boşa giderse zilleri birbirine kenetlenir. 1,6 sn boyunca karşılık veremez. Vuruş isabet ederse kısa bir geri adım atıp yeniden nişan alır.

**Sada’ya hazırlık** · Geniş kol hareketi darbeyi, kuşağın yönü tehlike hattını anlatır. İki saldırı üst üste geldiğinde ikinci hamlenin nereye düşeceğini daha ilkinden görebilirsin.

## 08 · Sada | Boss

Eski yolun altında asılı duran dev çatlak çan. Taş parmaklarını yere dayar. İki zincirinden birindeki altın bakla açıldığı anda çanın dili parlamaya başlar.

**Taş Avuç** · Tek elini kaldırıp hedefi avuç iziyle gösterir. 1 sn sonra elini indirir, ardından Tokmakçı’nın alçak halkasını yollar. Parmakların dışına çık. Halkanın üstünden zıpla veya avucun yanındaki boşluğa sokul.

**Üçüncü Çan** · İlk seste ayaklarına A mührü düşer. 1,2 sn sonra B mührü o an bulunduğun yere düşer. İki mührün arasında bir şerit belirir. 1 sn sonra üçüncü çan şeridi vurur. Yerinde beklersen tek küçük daire oluşur.

**Zinciri kır** · İlk mührü altın baklanın bir yanına bırak. Diğer yana koşup ikinci mührü koy ve şeritten çık. Yalnızca iki ayrı mühür arasındaki şerit baklayı kırar. Sada 2,2 sn yere çöker. Çan gövdesi dövüş boyunca hasar alır.

**İkinci evre** · %50 canda ilk bakla kapanır, diğer zincirin baklası açılır. Artık üçüncü vuruştan 1 sn sonra B’den alçak bir halka yayılır. Baklayı kırmak o halkayı da susturur. Her evrede bir zincir kırılabilir.

## Birlikte nasıl oynarlar?

| Eşleşme | Oyuncunun kararı | Sonuç |
|---|---|---|
| Koçbaş + İplikçi | İpi sökmek mi, arkasına geçmek mi? | Koçbaş ipe takılırsa ip kopar. Koçbaş 1,2 sn yerde kalır. |
| Çatalgaga + Tokmakçı | Geri çekilmek mi, iki atışın ortasından ilerlemek mi? | Ortadan ilerlersen doğrudan halkanın güvenli merkezine girebilirsin. |
| Yas Güvesi + Kandilci | Diriltmeyi kendin mi keseceksin, dalışı mı kullanacaksın? | Dalış feneri söndürür. Güve de Kandilci’nin yanında yerde kalır. |

## İlk denemenin kuralları

- **Okunabilirlik.** Kesik çizgi sıradaki saldırıyı, dolu şerit yaklaşan darbeyi gösterir. Diz altı engellerde zeminden yükselen kısa çentikler kullan. Oyuncu rengi ayırt edemediğinde veya ses kapalıyken de kaçış kararı verebilsin.
- **Hareket.** Her normal saldırıdan koşarak, yerini koruyarak veya normal zıplayarak kaçılabilsin. Her kahramanın Shift’i farklı. Gergin ipler ve elitlerin ikinci vuruşları dahil aynı anda en çok iki tehdit olsun. Ortak bir güvenli yol kalmazsa ikinci saldırı ertelensin.
- **Elitler.** İlk denemede aynı anda tek elit kullan. Ek hamleyi vücudundaki ayrıntı önceden göstersin. Canı ve hasarı sabit tutup önce yalnızca davranış değişikliğini sına.
- **Hedef kuralları.** Normal düşmanları Kumbaba R, Elder E ve Saya’nın sekmesi için geçerli hedef say. Zilbaz ve Sada’da uzun tutma ve fırlatmayı sendeleme birikimine çevir. Hasar kısmı çalışsın. İğneler kombo hedefi sayılmasın.
- **İlk üçlü.** Önce Koçbaş, İplikçi ve Çatalgaga. Aynı kahramanla bir hücumu yana çıkarak, birini ipe çarptırarak atlat. Ardından iki mermi arasından ilerle. Oyuncu bu farkı açıklama görmeden keşfedebiliyor mu?

### Denge için başlangıç değerleri

| Düşman | Can | Tek isabet hasarı | Saldırıya hazırlık |
|---|---:|---|---|
| Koçbaş | 84 | 16 | 0,8 sn |
| Çatalgaga | 42 | 12, yaylım başına en fazla bir isabet | 0,9 sn |
| İplikçi | 42 | 10 | 1 sn |
| Tokmakçı | 112 | 20 | 1,1 sn |
| Yas Güvesi | 54 | 14 | 0,85 sn |
| Kandilci | 42 | 8, yalnızca alev | 0,8 sn alev / 2,4 sn diriltme |
| Zilbaz | 320 | 18, her zil vuruşu | 0,9 sn |
| Sada | 720 | 20 avuç / 24 şerit / 12 halka | 1 sn avuç / 2,2 sn mühür dizisi |

**Ölçek.** Kumbaba’nın Momentum’suz temel üçlüsü ana hedefe 12 + 12 + 18 = 42 vuruyor. Scorch’un üç temel ateş topu 48 vuruyor. Hafif düşmanın 42 canı iki kahramanda da üç isabete denk geliyor. Üst üste binen el ve dalga aynı saldırıda bir kez hasar versin.

**Güncellemeden sonra.** Colossus ile Shift kullanmadan kaçışı, Kumbaba ile yakın dövüş ve hedef seçimini, Scorch ile menzilli saldırıyı, Liora ile yansıtmayı dene. Saya’nın hedef değiştirmesini ve Elder’ın sarmaşığını kontrol et. Ardından kalan kahramanlarla süreleri karşılaştır. Bu turda motor kodu, oynanabilir içerik ve bölüm tasarımı yok.

### AFOR’dan alınan dayanaklar

- [Nehir muhafızlarının taş yol kökeni ve renkleri](../../art/siege.mjs#L415) · [Muhafız kampı](../../preview/AFOR-Bruiser-Camp.png)
- [Kahramanlar, yetenekler ve Varek’in iki çanı](../oynanis.md) · [Liora](../liora.md) · [Saya](../saya.md)

Yankı Alayı, üçüncü çan ve düşman etkileşimleri bu taslağa ait. Oyun içi karşılıkları güncellenmiş Susuki üzerinde denendikten sonra kesinleşecek.
