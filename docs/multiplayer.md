# İnternette Arena ve Twin Gates

[Kurulum](../README.md) · [Kaynak kodu](../src/bin/field/roster/duel) · [Darbe testleri](../src/bin/field/roster/duel/impact_tests.rs)

## Tarayıcıda eşleştirme

1. **Choose mode** ekranında **Profile** seçeneğini aç. Kalem simgesine tıklayıp adını yaz ve Enter’a bas. Kahramanını değiştirmek için portresine tıkla ve **Save changes** ile kaydet. Misafir olarak hemen oynayabilirsin. Misafir kaydın bu tarayıcıya bağlıdır. Başka bir cihazdan devam etmek için **Sign in with Discord** ile Baylel ID’ye giriş yap. İki kaydı inceleyip **Link progress** ile misafir kaydını kalıcı olarak taşı veya **Keep separate** ile ayrı tut. Mevcut hesabında adın ve kahramanın korunur, tamamlanmış maç sayıları toplanır. Bağlamayı daha sonra **Link guest progress** ile de yapabilirsin. **Sign out** ile bu tarayıcıda tekrar misafir olarak oynarsın.
2. Arkadaşlarınla aynı takımda oynamak için **Create party** ile grup kur. Grup koduna tıklayıp 10 karakterlik kodu kopyala ve paylaş. Arkadaşların **Choose mode** ekranında **Join party** seçeneğini açıp kodu girsin ve **Join** ile katılsın. Grup üyeleri farklı kahramanlar seçmeli. Grup özel oda açmaz.
3. Tek başınaysan veya grup lideriysen **Find match** ile aramayı başlat. Arena’da iki gerçek oyuncu karşılaşır. Twin Gates’te 2’ye 2 için en fazla iki, 3’e 3 için en fazla üç kişi aynı grupta olabilir. Grup üyelerinden biri aramayı iptal ederse tüm grup kuyruktan çıkar.
4. Uyumluluk koşullarını sağlayan tam kadro hazırsa maç hemen başlar. Twin Gates’te en az iki gerçek oyuncu varsa ilk oyuncunun 20 saniyelik bekleme süresinin ardından eksikleri botlar tamamlar. Örneğin 2’ye 2 için üç, 3’e 3 için beş oyuncu varsa bir bot eklenir. İki arkadaş tek grup olarak beklerse karşı takımın tamamı bot olabilir.
5. Maç sırasında **Players** ile takımları gör, **F9** ile ayrıl. Oyuncu seviyesi 1’den başlar. Tüm gerçek oyuncular aynı maç sonucunu doğruladığında herkes bir seviye kazanır. Erken ayrılma veya sonuçların uyuşmaması hâlinde seviye verilmez. Sonuç onaylandığında **Main menu (F9)** ile ana menüye dönebilir veya **Back to matchmaking** ile yeniden eşleştirmeye geçebilirsin. Twin Gates’te kahraman seviyesi her maçta yeniden başlar.

[Eşleştirme servisi](../services/matchmaking/README.md) grupları ve takımları yönetir. Oyun verisi iroh üzerinden iletilir. Aşağıdaki lobi ve davet adımları masaüstü sürümü içindir.

## Masaüstünde kodu paylaş ve katıl

Masaüstü oyuncuları aynı oyun sürümünü kullanarak Arena ve Twin Gates’te birlikte oynayabilir. Ana menüde kurucu **F7** ile lobi açar. **F7**’ye tekrar basıp kodu panoya alır. Misafirler **F8**’e basıp 12 karakterlik kodu yazar veya **Ctrl+V** ile yapıştırır. **Enter** bağlantıyı başlatır. Harita ve oyuncu sayısı kurucudan gelir. Eski bir davet kodunuz varsa kurucu yeni bir lobi açıp kodunu paylaşmalı.

| Lobide | İşlem |
|---|---|
| Herkes | Kahramanını portreden seçebilirsin. İlk altı kahraman için **F1–F6**, Elder için **7**, Saya için **8**, Varek için **9**, Master Ghoul için **N**, Silver Storm için **B**, Liora için **L** kullan. **YOU** kendi kartını işaretler. |
| Kurucu | **Tab** haritayı, **SET 1V1** iki kişilik modu açar. **3-4 FFA** ya da **2V2 / 3V3** ile grup moduna dönülür. Twin Gates’te bir **EAST** kartına tıklamak o oyuncuyla takım kurar. |
| Misafirler | **Enter** ile hazır olur veya hazır onayını geri çeker. Kahraman değişince o kişinin, harita veya takım değişince herkesin onayı yenilenir. |
| Maç | Kurucu oyuncular tamamlanıp hazır olunca **Enter**’a basar. **F8** veya kurucunun **Esc** menüsündeki **LOBBY** düğmesi herkesi lobiye döndürür. **F9** ayrılır. Sonuçta herkes **Backspace** ile onaylarsa rövanş başlar. |

**Arena FFA** üç veya dört kişiyle oynanır. Üç kişi hazır olduğunda kurucu **Enter** ile başlatabilir veya dördüncü kişiyi bekleyebilir. Üçlü maçta kahramanlar birbirine eşit mesafede başlar. Bir raundun süresi 75 saniyedir. Tek kişi kaldığında veya süre dolduğunda raund biter. Süre dolunca en yüksek can oranı kazanır. Liderlerin oranı eşitse puan verilmez. İki raund alan kazanır.

**Twin Gates** dört kişi hazırken **2v2**, altı kişi hazırken **3v3** başlar. Beş kişilik lobi bir kişi daha bekler. Kurucu beşinci oyuncu katılmadan önce Twin Gates’e geçmelidir. Takım arkadaşları farklı kahramanlar seçer. Aynı kahraman iki takımda birden yer alabilir. Bir koridoru açıp rakip core’u yok eden takım kazanır.

Twin Gates’te [seviye, XP ve yetenek seçimi](twin-gates.md#kişisel-xp-ve-yetenekler) oyuncuya aittir. Aynı takımdaki oyuncuların seviyeleri farklı olabilir. Öldürdüğün orman yaratığının XP’sini sen alırsın. Kampı bitirince iki yaratık da takımın için savaşır. Yeşil küreyi aldığında yakınındaki takım arkadaşların da iyileşir.

![Serbest Arena’da dört oyuncu ve raund puanları](../preview/Harmony-Arena-FFA.png)

## Bağlantı ve kopma

- `CHECK YOUR CODE` veya `ENTER 12 CHARACTERS` görünürse kodu tekrar kopyala. Boşluklar ve tireler isteğe bağlıdır. 0, 1, I ve O kullanılmaz.
- `OLD INVITE / UPDATE BOTH GAMES` uyarısında herkes oyunu güncelledikten sonra kurucu yeni bir lobi kodu paylaşmalı.
- `LOBBY FULL` tüm yerlerin dolu olduğunu, `MATCH IN PROGRESS` kurucunun maçı başlatmış olduğunu gösterir. Kurucu **F8** ile lobiye dönebilir.
- Bir misafir ayrılırsa maç sona erer ve kalanlar aynı kodla yeni bir maça hazırlanabilir. Boş yere tekrar girilebilir. Kurucu çıkarsa oda kapanır. Kurucunun tek başına beklediği lobi 30 dakika hareketsiz kalırsa kapanır.
- `LOBBY NOT FOUND` veya `JOIN TIMEOUT` durumunda kurucunun lobiyi açık tuttuğundan, herkesin aynı sürümü kullandığından ve iroh ağına erişebildiğinden emin ol.
- **DIRECT** kurucuyla doğrudan veri iletimini, **RELAY** iroh aktarmasını gösterir. **MS** tahmini gidiş dönüş süresidir. Kurucu en yüksek değeri, konuk kurucuyla arasındaki değeri görür.

Kod bir özel davettir. Yalnızca katılmasını istediğin kişilerle paylaş. Bağlantı kodu, panodaki metin veya ağ kimliği test kayıtlarına yazılmaz. Oyunun arkadaş maçları için merkezi bir maç sunucusu, otomatik kurucu devri veya hile önleme servisi yoktur.

## Kodda nereden başlamalı?

| Parça | Kaynak ve görev |
|---|---|
| Lobi kodu | [code.rs](../src/bin/field/net/lobby/code.rs) 52 rastgele bit, 3 bit aktarma seçimi ve son karakterde yazım kontrolü kullanır. Geçici arama bağlantısı yalnızca aktarma üzerinden çalışır. Kodu bilen kişi geçici bağlantı bilgisini alır. Asıl oyun kimliği ve 16 baytlık davet anahtarı bağımsız üretilir. |
| Lobi yönetimi | [state.rs](../src/bin/field/net/lobby/state.rs) kararlı P1–P6 numaralarını maçtaki yerlere eşler. [host.rs](../src/bin/field/net/lobby/host.rs) oyuncuyu bağlantısından tanır, katılımı ve hazır onaylarını yönetir, komutları kalan oyunculara sırayla iletir. |
| Arayüz | [Lobi ekranı](../src/bin/field/roster/duel/interface/lobby.rs) ve [oyun geçişleri](../src/bin/field/roster/duel/session/party.rs) kod, kopyalama, takım seçimi ve maça girişi yönetir. |
| Simülasyon | [sync.rs](../src/bin/field/roster/duel/sync.rs) bütün oyuncuların komutları ulaşınca onaylı kareyi ilerletir. Eksik oyuncuların hareketi son basılı tuşlardan tahmin edilir. Gelen diğer oyuncuların komutları bekletilmez. |
| Çarpışmalar | [contacts.rs](../src/bin/field/roster/duel/contacts.rs) her 60 Hz komut için iki adet 120 Hz adım çalıştırır. Tüm saldırganların isabetleri toplanır ve her savunmacının kalkanı bir kez hesaplanır. |
| Twin Gates | [siege.rs](../src/bin/field/roster/duel/siege.rs) ve [lanes.rs](../src/bin/field/roster/duel/siege/lanes.rs) takım başına sekiz kule, bir core ve dört çeşmeyi izler. Her takımın koridor minyonları için 50, ele geçirilen kamp birlikleri için 16 yuvası vardır. Sekiz kampta toplam 16 tarafsız birim bulunur. Rakip kahramanlar 0, 96 ve 97, rakip çeşmeler 92–95 numaralı hedef yuvalarını kullanır. Takım arkadaşına hedef yuvası atanmaz. |
| Sunum | [Kamera](../src/bin/field/roster/duel/camera.rs), [HUD](../src/bin/field/roster/duel/interface/four.rs) ve [sesler](../src/bin/field/roster/duel/sfx.rs) oyuncuya özeldir. Yetenek başlangıcı yerel tahminden duyulabilir. İsabetler onaylı kareden gelir. |

## Zaman ve paket biçimi

Kurucuyla misafirlerin her biri arasında bir iroh QUIC bağlantısı var. Oyuncu yalnızca kendi komutlarını gönderir. Paketler oyuncunun sahadaki konumunu veya canını taşımaz. Kurucu, alıcıya kendi komutunu geri göndermez. Aktarmalı bağlantıda ardışık komutlar yaklaşık 25 ms aralıklarla birleştirilebilir. Doğrudan bağlantıda bu bekleme uygulanmaz. Her maçta ve lobiye dönüşte oturum sayacı değişir. Önceki maçtan geciken tuşlar yeni maça uygulanmaz.

Tahmin sınırı 1’e 1 için 20, üç, dört ve altı kişilik maçlarda 32 komuttur. Sınır bağlantı gecikmesi için ayrılan üst paydır. Hazır komutlar hemen işlenir. Misafirler, kurucunun aldığı sıra numarasıyla kendi aldıkları sıra numarasını karşılaştırır ve komut üretim hızını kademeli olarak dengeler. Simülasyonun adım süresi her zaman sabittir. Gecikme artarsa henüz onaylanmamış hareketlerde düzeltme görülebilir.

[Taşıma biçimi](../src/bin/field/net/lobby/wire.rs) 32 bayttır. İlk sekiz bayt ileti türünü, oyuncuyu, zamanlama bilgisini ve maç sayacını taşır. Geri kalan 24 bayt komuta veya oyuncu listesine ayrılır. Özel lobiler `baylel/harmony-arena/lobby/48`, hızlı eşleşmeler `baylel/harmony-arena/quick/48`, geçici aramalar `baylel/harmony-arena/locator/2` protokolünü kullanır.

[Doğrudan bağlantı](../src/bin/field/net.rs) için protokol `baylel/harmony-arena/duel/48`. Masaüstünde uzun davetlerin başında Arena için `HA48-`, Twin Gates için `TG49-` bulunur. **F8** ile girilen 12 karakterlik lobi koduna bu ön ekleri ekleme.

Yetenek seçimi tek karelik bir komuttur. Oyun puanı ve seviye koşulunu her istemcide tekrar denetler. Bir kare yeniden hesaplandığında kamp, küre taşıyıcıları, iyileşme ve XP de aynı girdilerden üretilir. Bu bilgiler [durum karşılaştırmasına](../src/bin/field/roster/duel/siege.rs) dahildir.

Maçta **F1–F6**, **7–9**, **N**, **B**, **L** veya **Esc** menüsünde portre seçimi tek karelik bir komut üretir. [Kahraman değişimi](../src/bin/field/roster/duel/switch.rs) yerel tahmin ve tekrar hesaplama sırasında aynı oyun saatini kullanır. Konum, can oranı, seviye bonusu, rakibin uyguladığı kontroller ve yetenek süreleri saklanır. Twin Gates’te yeniden doğma süresi, düştüğün anda 12 saniyeye geçen her tam dakika için 1 saniye eklenerek belirlenir. Beklerken kahraman değiştirmek veya maç saatinin yeni bir dakikaya geçmesi sayacı etkilemez. Ses seviyeleri yereldir. Menü açıkken çevrim içi istemci hareket ve saldırı göndermeden maç adımlarını iletmeye devam eder.

Her misafir saniyede 60 komut üretir. Taşıma ek yükü hariç misafir başına gönderim yaklaşık 1.920 bayt/sn’dir. Dört kişilik maçta 5.760 bayt/sn, altı kişilik maçta 9.600 bayt/sn alınır. Aşağıdaki tablo 24 baytlık komut içeriğini gösterir.

| Baytlar | İçerik |
|---|---|
| 0–3 | Girdi sıra numarası |
| 4–7 | Onaylanan son kare |
| 8–11 | Onaylanan durumun 32 bitlik karşılaştırma değeri |
| 12–13 | Tuşlar, kilit, nişan, kahraman veya yetenek seçimi, rövanş oyu |
| 14–15 | İki işaretli hareket bileşeni |
| 16–19 | Alt 30 bit çeyrek birim duyarlıkta zemin noktasını, üst 2 bit Bekonto’nun mühimmat seçimini taşır. Yatayda ±5.600, dikeyde ±2.800 birimlik aralık haritanın tamamını kapsar. |
| 20–23 | Nişan yönünün iki işaretli 16 bitlik bileşeni |

Kahraman değiştirme komutunda 14. ve 7. bitler açıktır. En düşük dört bit 1–12 aralığındaki kahraman numarasını taşır. Elder’ın seçim numarası 7, Saya’nınki 8, Varek’inki 9, Master Ghoul’unki 10, Silver Storm’unki 11, Liora’nınki 12’dir. Yetenek açma komutunda 14. ve 6. bitler açık, 7. bit kapalıdır. Alt bitler 1–7 arasında bir yetenek yuvası taşır. Çeşmeden içme komutunda 14. ve 5. bitler açıktır. Rövanş oylamasında 14. bit açık, 5–7. bitler kapalıdır. Bu komutlar tek kullanımlıktır. Seçim ve saldırı aynı karede toplanırsa seçim uygulanır.

Çok baytlı alanlar little-endian sıralıdır. `Contest::signature` belirli alanlardan üretilen bir tutarlılık kontrolüdür. `STATE MISMATCH` alındığında ilk farklı onaylı kareyi ve iki derlemenin sürümünü karşılaştır.

Elder’ın **E** sarmaşığı her adımda komuttaki zemin noktasına doğru döner. İsabet anında sabitlenen dalış noktasına gitmek için 1,5 saniye içinde ikinci bir E komutu gerekir. Tutulma süresi ve dalış hakkı ayrı sayaçlarla takip edilir. **Q** iki küçük Treant çağırır. Her biri ayrı hedef alır, ayrı hasar görür ve kendi konumundan saldırır. Sağ tık duvarı kurar, sağ tuşun basılı olduğu kareler dalların ne zaman fırlatılacağını belirler. Tüm oyuncular duvarı, mermileri ve çağrılan birimleri kendi simülasyonlarında hesaplar. Twin Gates 2v2’de 97–106 ve 107–116 numaralı hedef yuvaları iki rakibin C bitkilerine, R çağrılarına ve küçük Treant’larına ayrılır. 3v3’te üç rakibin çağırdığı birimler için sırasıyla 98–107, 108–117 ve 118–127 aralıkları ayrılır. Bunlar kahraman veya koridor minyonu sayılmaz. Dallar sadece rakiplerin çarpışma haritasına eklenir.

Küçük harita ve U ile açılan taktik harita, yerel oyuncunun takımına göre çizilir. İki takımın gördüğü işaretler farklı olabilir. Görüş filtresi simülasyondaki hedef yuvalarını değiştirmez.

## Grup maçlarının testleri

İlk dört test çevrimdışı çalışır. `six_` filtresiyle çağrılan testler ağ bağlantısı kurmadan altı oyuncunun komut iletimini, farklı gecikmelere sahip istemcileri, hedef yuvalarını ve lobiye dönüşü sınar. İnternet testleri dahili iroh aktarmalarını kullanır.

`private_lobby` testleri dört oyuncuyla Arena ve 2v2 oynatır. Ardından aynı lobiye iki Ghoul katılır, biri Batı’da diğeri Doğu’da yer alır. Beşinci oyuncu geldiğinde maç başlatılamaz. Altıncı oyuncu geldiğinde aynı takımda yinelenen bir seçim denenir. 3v3 başlayınca altı istemcinin her biri 45 paket gönderir ve diğer beşinden toplam 225 paketi doğru sırada alır. Son olarak bir oyuncu ayrılır ve yerine yenisi katılır. Testlerden birinde doğrudan bağlantıya izin verilir, diğerinde tüm trafik aktarma sunucusundan geçer.

`four_process_lobby` kurucuyla birlikte dört ayrı oyun süreci çalıştırır. Kodu standart girişten iletir ve sistem panosunu değiştirmez. İstemciler 45, 60, 75 ve 90 Hz hızlarındadır. Birinin 410 ms duraklamasının ardından Arena ve Twin Gates’te onaylı durumlar karşılaştırılır. P2 ayrılınca aynı lobide P1, P3 ve P4 üç kişilik FFA oynar. P3 de ayrılınca P1 ve P4 düelloya geçer.

```powershell
cargo test --release --locked --bin field four_tests
cargo test --release --locked --bin field six_
cargo test --release --locked --bin field lobby_tests
cargo test --release --locked --bin field net::lobby
cargo test --release --locked --bin field private_lobby -- --ignored --test-threads=1
cargo test --release --locked --bin field four_process_lobby -- --ignored --nocapture
try {
    $env:ARENA_VIA_RELAY = "1"
    $env:ARENA_FULL_MATCH = "1"
    cargo test --release --locked --bin field four_process_lobby -- --ignored --nocapture
} finally {
    Remove-Item Env:ARENA_VIA_RELAY, Env:ARENA_FULL_MATCH -ErrorAction SilentlyContinue
}
```

`ARENA_FULL_MATCH` seçilirse her iki dört kişilik maçta da sonuç ve rövanşa kadar oynanır. Bu testlerde saldırı ve hareketler gerçek oyun komutlarıyla üretilir. Oyuncuların başlangıçta karşılıklı saldırmasının ardından savunma tarafı bekler. Aynı makinede başlatılan süreçler farklı ev ağlarının tamamını temsil etmez.

`timing stage` satırında her süreç için bekleme sayısı, ardışık en uzun bekleme ve toplam bekleme ayrı yazılır. Bunlar yerel tahmin sınırına gelindiğinde ilerlemeyen görüntü karelerinin sürelerinden hesaplanır. Ağ gecikmesini ise `rtt` alanı gösterir. İlk sahne Arena, ikincisi Twin Gates, sonuncusu iki kişilik düellodur.

### Dört kişilik Windows x64 denemesi · 25 Aralık 2026

**v0.7.1** denemesinde aynı bilgisayardaki dört ayrı oyun süreci, Elder’ın Q ile küçük Treant çağırdığını doğruladı. Arena’da 493. karede, Twin Gates 2v2’de 813. karede tüm oyuncuların durumları eşleşti. Aynı lobide üç kişilik Arena ve iki kişilik düelloya geçildi. İki durumda da 265. karede kalan oyuncuların durumları eşleşti. Ayrı bir tam maç denemesinde dört oyuncu Arena’da ve Twin Gates’te kazananı doğruladı. Her iki rövanş da başladı.

**v0.7.0** denemesinde kurucu ve üç misafir aynı Windows bilgisayarında ayrı süreçlerle kodlu lobiye girdi. Misafirlerden biri Elder’ı 7 ile seçti. Arena’da 493. karede, Twin Gates 2v2’de 813. karede bütün katılımcıların doğruladığı durumlar eşleşti. Sırasıyla üç kişilik Arena ve iki kişilik düelloya geçildi. Her iki maçta da 265. karede kalan oyuncuların durumları eşleşti. Tam maç denemesinde dört oyuncu hem Arena hem de Twin Gates için aynı kazananı gördü ve her iki rövanş da başladı.

**v0.6.0** ile aynı Windows bilgisayarında kurucu ve üç misafir ayrı süreçlerde çalıştı. Arena’da 493. karede, Twin Gates 2v2’de 813. karede dört oyuncunun da onayladığı oyun durumları eşleşti. Lobi iki oyuncuya düştükten sonra 265. karede iki oyuncu aynı oyun durumunu gördü.

Aktarmalı bağlantıdaki tam maç denemesinde dört oyuncu sırasıyla Q, C, E ve sağ tık yeteneklerini açtı. Batıdan bir oyuncu kuzeybatı kampını temizledi. Takım arkadaşı koridorda ilerledi. Kurucunun 1.112. karedeki kaydında aynı takımın iki oyuncusu 97 ve 68 XP’ye, diğer iki oyuncu 32’şer XP’ye sahipti. Dört istemci de kamp savaşçılarının katıldığını, oyuncuların farklı XP kazandığını ve maç sonunda aynı takımın kazandığını doğruladı. Dördü de yeni kahramanlarla rövanşa geçti. Bağlantı testi için savunmacılar açılıştan sonra yerlerinde bekledi.

#### Önceki sürümden ölçümler

v0.5.0 için aynı bilgisayarda kurucu ile üç misafir ayrı süreçlerde çalıştı. Her süreç kendi komutlarını üretti. Dört oyuncunun onayladığı oyun durumu Arena’da 493. karede, Twin Gates’te 813. karede karşılaştırıldı.

| Deneme | Arena FFA | Twin Gates 2v2 |
|---|---|---|
| Otomatik bağlantı, aynı bilgisayarda doğrudan iletim | Dört durum eşleşti. P1 kazandı ve rövanş başladı. | Dört durum eşleşti. Batı takımı kazandı ve rövanş başladı. |
| Yalnızca aktarma, gözlenen ortanca gidiş dönüş süresi 205–206 ms | Dört durum eşleşti. P1 kazandı ve rövanş başladı. | Dört durum eşleşti. Batı takımı kazandı ve rövanş başladı. |

Her iki denemede de yeni kahramanlar seçildi ve rövanşta skor sıfırlandı. P2 ile P3 ayrıldıktan sonra kurucu lobi kapasitesini ikiye düşürdü. P1 ile P4’ün durumları 265. karede eşleşti. Ayrı bir testte dolu lobiye beşinci oyuncu alınmadı. Maç sırasında bir misafir ayrıldığında kalanlar aynı lobiye döndü ve boşalan yere yeni bir misafir katıldı.

Ayrı bir aktarma denemesinde kurucu, ekran üzerinden takım arkadaşını seçti. Misafirlerden biri portreye tıklayarak kahraman seçti, diğeri hazır düğmesine bastı. Eşzamanlı başka oyun testleri çalışırken bir istemcide Twin Gates boyunca toplam 2,65 saniye komut beklemesi ölçüldü. Bu denemede tek bir kesintinin süresi ölçülmedi. Aynı senaryo tek başına tekrarlanınca 410 ms süren yapay duraklama dahil en uzun ardışık bekleme yaklaşık 133 ms oldu. Twin Gates’te kurucunun toplam beklemesi 50 ms, en uzun beklemesi yaklaşık 17 ms idi. Her iki denemede de dört oyuncu aynı kazananı gördü ve rövanşa geçti.

Bu süreler test sırasındaki bağlantıya aittir. Dört ayrı evden oynandığında gecikme değişebilir. Senaryodaki kazananlar kahramanların güç dengesini ölçmez.

## İki kişilik bağlantı testleri

Önce ağ bağlantısı gerektirmeyen testleri çalıştır. İlk test üç farklı kahraman eşleşmesini asimetrik gecikmeyle oynatır. Ardından 200 ms gidiş dönüş süresinde yerel komutların zamanlamasını ve Bekonto’nun ağıyla başlayan savrulmayı ayrı ayrı denetleyebilirsin.

```powershell
cargo test --release --locked --bin field asymmetric_jitter_resimulates_every_kit
cargo test --release --locked --bin field local_movement_and_cast_start
cargo test --release --locked --bin field delayed_net_and_impaler
cargo test --release --locked --bin field twin_gates_rollback_covers_all_kits_and_both_lanes
cargo test --release --locked --no-fail-fast
```

Aşağıdaki testler gerçek internet bağlantısı kullanır. `two_process_duel` ve `two_process_twin_gates` aynı programın iki işlemini başlatır. Davet anonim boruyla iletilir. Sistem panosu değişmez. `ARENA_FULL_MATCH` açıkken sonuç ve rövanş da doğrulanır. İki süreç de maçta kahraman değiştirir, ilk kahramanına geri döner ve eşinin seçimini doğrular. Konuk ses panelini yarım saniye açık tutar. Kısa senaryo Twin Gates’te 1.410, Arena’da 564. karede iki tarafın durumunu karşılaştırır. `ARENA_MIXED_FPS` ile 144 Hz ve 30 Hz istemcilerden biri 570 ms duraklatılır.

```powershell
cargo test --release --locked --bin field net::tests -- --include-ignored --nocapture
$env:ARENA_FULL_MATCH = '1'
$env:ARENA_MIXED_FPS = '1'
try {
    cargo test --release --locked --bin field two_process_duel -- --ignored --nocapture
    cargo test --release --locked --bin field two_process_twin_gates -- --ignored --nocapture
    $env:ARENA_VIA_RELAY = '1'
    cargo test --release --locked --bin field two_process_duel -- --ignored --nocapture
    cargo test --release --locked --bin field two_process_twin_gates -- --ignored --nocapture
} finally {
    $env:ARENA_FULL_MATCH = $null
    $env:ARENA_VIA_RELAY = $null
    $env:ARENA_MIXED_FPS = $null
}
```

### Önceki sürümde iki kişilik Windows x64 ölçümü · 25 Aralık 2026

Harmony Arena v0.4.0 ve Susuki v0.2.0 ile aynı bilgisayarda iki işlem çalıştı. Her bağlantı yolunda üç saniyelik başlangıçtan sonra 21 adet 24 baytlık paketin gidiş dönüş süresi ölçüldü.

| Yol | Ortanca RTT | p95 RTT | Arena ve Twin Gates |
|---|---:|---:|---|
| Otomatik, aynı bilgisayarda DIRECT | 0,17 ms | 0,21 ms | Her iki maçta da durum ve kazanan iki uçta eşleşti |
| Zorunlu RELAY EU | 203,99 ms | 214,09 ms | Her iki maçta da durum ve kazanan iki uçta eşleşti |

İlk istemci 144 Hz, ikincisi 30 Hz hızında çalıştı. Yavaş istemciyi ayrıca 570 ms duraklattık. Her iki haritada da maç içinde kahraman değişimleri iki uçta eşleşti. Konuk ses panelini açtığında simülasyon devam etti. Twin Gates’te her iki bağlantı yolunda da karşılıklı saldırıların ardından bir oyuncu savunmayı bıraktı. Üç kule ile core yıkıldı ve iki istemci aynı sonuçta buluştu. Dört maçta da Star Boy ile Bekonto rövanşı başladı. Hatalı davet ve dolu odaya üçüncü giriş denemeleri reddedildi.

İki ev arasındaki performans henüz ölçülmedi. Bir sonraki karşılaştırmada iki ayrı erişim noktasında aynı sürümü aç. Geri sayımda ve raund başladıktan 10 saniye sonra DIRECT veya RELAY bilgisini ve MS değerini kaydet. Her iki uçta yerel komutun ilk görüntülendiği kareyi, beklenen kare sayısını, düzeltme mesafesini ve yeniden simülasyon süresini ayrı değerlendir. Ağ rotası ve tahmin maliyeti farklı sorunlara işaret edebilir.

Optimizasyon için `Simulation::reconcile` içindeki `confirmed.clone()` ve tekrar oynatılan adımları profillemek iyi bir başlangıçtır. Özellikle çok sayıda görsel parça üreten sahnelerde ölç. Değişiklikten sonra aynı girdilerde `confirmed` ve `view` değerlerinin tekrar birleştiğini ve tek seferlik saldırıların ikinci kez çalmadığını doğrula.
