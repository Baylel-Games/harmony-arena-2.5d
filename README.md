# Harmony Arena 2.5D

Baylel Games’in Susuki ile geliştirilen piksel arena oyunu. Altı kahramanla çevrimdışı antrenman yapabilir, davet koduyla internet üzerinden 1’e 1 düello oynayabilir veya oyun içi tanıtımı izleyebilirsin.

**[Windows x64 paketini indir](https://github.com/Baylel-Games/harmony-arena-2.5d/releases/download/v0.2.0/Harmony-Arena-Online-Windows.zip)** · [Hızlı başlangıç](art/windows/BASLA.txt) · [Kahramanlar ve kontroller](docs/oynanis.md) · [Multiplayer geliştirme](docs/multiplayer.md)

[40 saniyelik tanıtım](https://github.com/Baylel-Games/harmony-arena-2.5d/releases/download/v0.2.0/Harmony-Arena-Tanitim.mp4) · [Telefon için yatay](https://github.com/Baylel-Games/harmony-arena-2.5d/releases/download/v0.2.0/Harmony-Arena-Tanitim-Mobil.mp4) · [Dikey 9:16](https://github.com/Baylel-Games/harmony-arena-2.5d/releases/download/v0.2.0/Harmony-Arena-Tanitim-Dikey.mp4) · [Bekonto’nun ağı ve savrulma](https://github.com/Baylel-Games/harmony-arena-2.5d/releases/download/v0.2.0/Harmony-Arena-Bekonto.mp4)

![Kumbaba, Scorch, Abar’aku, Colossus, Bekonto ve Star Boy](preview/Harmony-Arena-Online.png)

## İlk maç

ZIP’i bir klasöre çıkarıp `Harmony-Arena.exe` dosyasını aç. Bir karta tıkla veya 1–6 tuşlarıyla antrenmana gir. WASD ile koş, fareyle nişan al. Y ile karşı ateşi, F10 ile tanıtımı açabilirsin.

1. İkiniz de aynı sürümü açın. Seçim ekranında ok tuşlarıyla birer kahraman seçin.
2. Odayı kuran oyuncu **F7** ile daveti panoya alır. `INVITE COPIED` görünce kodu özel mesajla arkadaşına gönderir. Davet 10 dakika geçerlidir.
3. Diğer oyuncu **HA2-** ile başlayan kodun tamamını kopyalayıp oyunda **F8**’e basar. Avluda kendi halkan turkuaz, rakibinki mercan rengindedir.
4. İki raund kazanan maçı alır. Her raund 75 saniyedir. Süre dolunca kalan can oranı daha yüksek olan kazanır.
5. Rövanşta **F1–F6** ile kahramanını değiştir. İki oyuncu da **Backspace** ile onaylayınca maç başlar. **F9** odadan çıkar.

Oyun ilk bağlantıyı iroh ağı üzerinden kurar. **DIRECT** iki uç arasında doğrudan veri iletimini, **RELAY** sunucu üzerinden aktarmayı gösterir. **MS** iki oyuncu arasındaki tahmini gidiş dönüş süresidir. Antrenman ve tanıtım internet olmadan çalışır.

## v0.2.0’da denenebilecekler

- Normal isabetler kahramanı darbe yönünde sarsar. Güçlü saldırılar karakteri havaya kaldırır. Karakter zemine düştükten sonra ayağa kalkar ve kontrol oyuncuya döner.
- **Bekonto** ile C’ye basıp köpekleri yolla, ardından Q ile ağ at. Ağ gövdeye sarılır, dört köşesi yere gerilir. Sağ tıkı tam doldurup bıraktığında Impaler hedefi fırlatır ve bağı çözer.
- **Star Boy** altıncı sırada. Q ile yükselip sağ tıkı basılı tutarak havada nişan al.
- Bu sürümün düello simülasyonu değişti. Önceki sürümün davetleriyle bağlantı kurulmaz.

![Bekonto’nun av köpekleri ve Abar’aku’nun etrafında kapanan ağ](preview/Harmony-Arena-Bekonto.png)

## Kaynaktan çalıştırma

Windows x64 üzerinde Rust stable MSVC, Visual Studio C++ derleme araçları ve Windows SDK ile test edildi. Gerekli Susuki kaynakları, PNG katmanları, portreler, efektler ve sesler depoda. İlk Cargo derlemesi bağımlılıkları indirir. Oyun derlenirken Unreal Editor, Git LFS veya başka bir depo gerekmez.

```powershell
git clone https://github.com/Baylel-Games/harmony-arena-2.5d.git
Set-Location harmony-arena-2.5d
cargo test --release --locked --no-fail-fast
cargo run --release --locked --bin field
```

`field` ana oyun ve varsayılan çalıştırma hedefidir. `cargo run --release --locked --bin scorch` ayrı Scorch model önizlemesini açar. Windows paketini testleri ve lisanslarıyla oluşturmak için Python 3 ile `python art/windows/package.py` çalıştır. ZIP `out/online` altına yazılır.

| Çalışma alanı | Giriş noktası |
|---|---|
| Ağ bağlantısı ve rota | [net.rs](src/bin/field/net.rs) |
| Maç, girdi tahmini ve yeniden simülasyon | [duel.rs](src/bin/field/roster/duel.rs), [sync.rs](src/bin/field/roster/duel/sync.rs), [session.rs](src/bin/field/roster/duel/session.rs) |
| Darbe, savrulma ve toparlanma | [strike.rs](src/bin/field/strike.rs), [impact.rs](src/bin/field/roster/impact.rs), [testler](src/bin/field/roster/duel/impact_tests.rs) |
| Bekonto’nun ağı | [web.rs](src/bin/field/roster/bekonto/web.rs), [tekrarlanabilir sahne](src/bin/field/roster/duel/snare.rs) |
| Kahramanlar, VFX ve sinematik | [roster](src/bin/field/roster), [art](art), [reel](src/bin/field/roster/duel/reel) |
| Susuki | [d4fc470 ve yerel uyarlamalar](vendor/susuki/UPSTREAM.md), [motor lisansı](vendor/susuki/LICENSE) |

[Çekim, varlık üretimi ve performans notları](docs/gelistirme.md) · [Gecikme ölçümü ve internet testleri](docs/multiplayer.md)
