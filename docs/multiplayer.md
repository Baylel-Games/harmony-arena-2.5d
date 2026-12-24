# İnternet düellosu

[Kurulum](../README.md) · [Kaynak kodu](../src/bin/field/roster/duel) · [Darbe testleri](../src/bin/field/roster/duel/impact_tests.rs)

Davetli iki oyuncu aynı simülasyonu çalıştırır. İlk bağlantıyı iroh kurar. Her iki uç da doğrudan yol arar ve gerektiğinde aktarma sunucusunu kullanır. Bu sürümde merkezi maç sunucusu veya hile önleme servisi bulunmuyor.

![İki kahramanın düellosu](../preview/Harmony-Arena-Duel.png)

## Kodda nereden başlamalı?

| Adım | Dosya ve işlev | İncelenecek davranış |
|---|---|---|
| Oda ve taşıma | [net.rs](../src/bin/field/net.rs) | Geçici kimlik, 10 dakikalık davet, iroh bağlantısı, yol seçimi ve RTT. Orijinal davet kodlarını kayıtlara koyma. |
| Girdi toplama | [session.rs](../src/bin/field/roster/duel/session.rs) · `Game::play_frame` | Yerel cihazın kare hızından bağımsız 60 Hz komut üretimi. Tek seferlik basışları tüketir. Rakip iki kareden fazla öndeyse saati geçici olarak 1,12 kat hızlandırır. |
| Komut | [duel.rs](../src/bin/field/roster/duel.rs) · `Command` | Hareketi ve nişanı dünya koordinatlarına çevirir. Can, konum, kamera ve görüntü boyutu karşıya gönderilmez. |
| Tahmin ve düzeltme | [sync.rs](../src/bin/field/roster/duel/sync.rs) · `Match::reconcile` | İki komut da gelince `confirmed` ilerler. `view` kopyasına henüz onaylanmamış yerel komutlar ve rakibin son basılı tuşları uygulanır. |
| İsabet | [duel.rs](../src/bin/field/roster/duel.rs) · `Duel::substep` | Her komutta iki adet 120 Hz adım çalışır. İki tarafın vuruşu alınır, savunma çözülür ve hasar uygulanır. Aynı anda savrulma mümkündür. |
| Tepki | [impact.rs](../src/bin/field/roster/impact.rs) · `Response` | Savrulma sayacı, yön, uçuş ve kısa koruma süresi geri sarılabilir durumun parçasıdır. Ağın yakalama alanı görsel iplerden bağımsızdır. |
| Sunum | [sfx.rs](../src/bin/field/roster/duel/sfx.rs), [camera.rs](../src/bin/field/roster/duel/camera.rs) | Yerel saldırı sesi tahminle başlar. Karşı saldırı, isabet ve sonuç sesleri onay bekler. Kamera değişikliği maç sonucunu değiştirmemeli. |

## Zaman ve paket biçimi

`WINDOW = 20` en çok 333 ms ileri tahmine izin verir. Bu üst sınıra ulaşılırsa girdi akışı yetişene kadar yeni adım bekler. Sabit bir gecikme eklenmez. 200 ms gidiş dönüşte simetrik bir hatta son rakip girdisi yaklaşık 6 komut geridedir. Kendi karakterin hemen hareket eder. Rakip o sırada yön veya savunma değiştirdiyse düzeltme görebilirsin.

`HA2-` daveti ve `baylel/harmony-arena/duel/2` protokolü v0.2.0 ile kullanılır. Aynı kod tabanından derlenmiş iki istemciyle çalış. Simülasyon veya komut uyumluluğu bozulduğunda ikisini de güncelle. İki uç sıralı ve güvenilir akışla saniyede 60 adet 24 baytlık komut gönderir. Taşıma ek yükü hariç yön başına 1.440 bayt/sn eder.

| Baytlar | İçerik |
|---|---|
| 0–3 | Girdi sıra numarası |
| 4–7 | Onaylanan son kare |
| 8–11 | Onaylanan durumun 32 bitlik karşılaştırma değeri |
| 12–13 | Tuşlar, kilit, nişan ve rövanş seçimi |
| 14–15 | İki işaretli hareket bileşeni |
| 16–19, 20–23 | Her eksen için zemin konumu ve nişan yönü. Konumların üst bitleri Bekonto’nun mühimmat seçimini taşır. |

Çok baytlı alanlar little-endian sıralıdır. `Duel::signature` belirli alanlardan üretilen bir tutarlılık kontrolüdür. `STATE MISMATCH` alındığında ilk farklı onaylı kareyi ve iki derlemenin sürümünü karşılaştır.

## Değişikliği ölç

Önce ağ bağlantısı gerektirmeyen testleri çalıştır. Asimetrik gecikmede altı kahraman, 200 ms gidiş dönüşte yerel komut zamanı ve Bekonto’nun ağıyla başlayan savrulma ayrı ayrı kontrol edilebilir.

```powershell
cargo test --release --locked --bin field asymmetric_jitter_resimulates_every_kit
cargo test --release --locked --bin field local_movement_and_cast_start
cargo test --release --locked --bin field delayed_net_and_impaler
cargo test --release --locked --no-fail-fast
```

Aşağıdaki testler gerçek internet bağlantısı kullanır. `two_process_duel` aynı programın iki işlemini başlatır. Daveti anonim boruyla iletir ve sistem panosunu değiştirmez. İkinci koşuda 144 Hz ve 30 Hz istemcilerden biri 570 ms duraklatılır.

```powershell
cargo test --release --locked --bin field net::tests -- --include-ignored --nocapture
$env:ARENA_FULL_MATCH = '1'
try {
    cargo test --release --locked --bin field two_process_duel -- --ignored --nocapture
    $env:ARENA_VIA_RELAY = '1'
    $env:ARENA_MIXED_FPS = '1'
    cargo test --release --locked --bin field two_process_duel -- --ignored --nocapture
} finally {
    $env:ARENA_FULL_MATCH = $null
    $env:ARENA_VIA_RELAY = $null
    $env:ARENA_MIXED_FPS = $null
}
```

### Windows x64 ölçümü · 24 Aralık 2026

Susuki v0.2.0 ve Windows x64 paketinin derleme ayarlarıyla aynı makinede iki işlem çalıştı. Her yol için üç saniyelik başlangıç süresinden sonra 21 adet 24 baytlık gidiş dönüş ölçüldü.

| Yol | Ortanca RTT | p95 RTT | Maç ve rövanş |
|---|---:|---:|---|
| Otomatik, aynı bilgisayarda DIRECT | 0,20 ms | 0,26 ms | İki uçta aynı durum ve kazanan |
| Zorunlu RELAY EU | 206,84 ms | 243,21 ms | Farklı kare hızları ve duraklamaya rağmen aynı durum ve kazanan |

Her iki koşuda Star Boy ile Bekonto rövanşı başladı. Hatalı davet ve dolu odaya üçüncü giriş denemeleri reddedildi.

İki ev arasındaki performans henüz ölçülmedi. Bir sonraki karşılaştırmada iki ayrı erişim noktasında aynı sürümü aç. Geri sayımda ve raund başladıktan 10 saniye sonra DIRECT veya RELAY bilgisini ve MS değerini kaydet. Her iki uçta yerel komutun ilk görüntülendiği kareyi, beklenen kare sayısını, düzeltme mesafesini ve yeniden simülasyon süresini ayrı değerlendir. Ağ rotası ve tahmin maliyeti farklı sorunlara işaret edebilir.

Optimizasyon için `Match::reconcile` içindeki `confirmed.clone()` ve tekrar oynatılan adımları profillemek iyi bir başlangıçtır. Özellikle çok sayıda görsel parça üreten sahnelerde ölç. Değişiklikten sonra aynı girdilerde `confirmed` ve `view` değerlerinin tekrar birleştiğini ve tek seferlik saldırıların ikinci kez çalmadığını doğrula.
