# Ze · Antrenman

Ze'nin modeli ve hareketleri masaüstünde ayrı bir sahnede denenebilir.
Bu sahne kendi doku atlasını kullanır. Kahraman listesini, çevrim içi
kimlikleri ve tarayıcı paketini değiştirmez.

```sh
cargo run --locked --release --bin field -- --scene ze
```

| Tuş | Hareket |
| --- | --- |
| WASD / Ctrl + WASD | Koş / yürü |
| Fare | Nişan al |
| E | Mankene, ağaca veya kayaya tutun. Kısa basınca yarım tur atar. Basılı tutup bırakınca teğet yönde fırlar |
| WASD + E | Atış sırasında salınım yönünü seç. Salınım sırasında hareket yönünde hızlan veya ters yönde yavaşla |
| Sağ tık | Salınırken basılı tutarak kabloyu kısalt ve hızlan |
| Salınırken sol tık | Kabloyu bırakıp pençe saldırısına geç |
| Sol tık veya J | Pençe saldırısı. Dört vuruşu zincirlemek için basılı tut |
| Shift | Hareket yönünde 155 birim atıl. Dururken imleci izler |
| C | Wild Rush aç/kapat. Altı saniye boyunca dört ayak üzerinde koş. Saldırıyla biter |
| Boşluk | Zıpla |
| V | Yakın ve normal kamera arasında geçiş yap |
| Z / X | Kamerayı çevir |
| Backspace | Ze ve iki mankeni başlangıç durumuna getir |

Antrenmanda sağdaki mankene nişan alıp sol tıkı basılı tut.
İlk üç vuruş 7'şer, son vuruş 15 hasar verir. Mankenin canı iki saniye
hasar almazsa yenilenir. Hareketleri tekrar denemek için bekleme süresi yok.

Sağdaki mankene nişan al. W ile E'ye birlikte basıp mankenin üstünden,
S ile E'ye birlikte basıp altından geç. Menzildeki ilk hedefi turkuaz işaret
gösterir. Mankenin yakınından geçerken her atışta bir kez 18 hasar verirsin.
Kırmızı akçaağaçta sağ tıkla kabloyu kısalt. Kablo altın rengine döner.
Kesik çizgi E'yi bıraktığında fırlayacağın yönü gösterir. Önüne başka bir
engel girerse kablo bırakılır. Bu deneme yalnızca yerel antrenmanda çalışır.

## Model ve önizleme

`art/ze/pose.mjs` eklem hareketlerini ve süreleri, `art/ze/sculpt.mjs`
ise gövdeyi, kulakları, gözlüğü ve her elin üç pençesini oluşturur.
Düzenlemelerden sonra depo kökünde Node 22 veya daha yeni bir sürümle
`node art/ze.mjs` çalıştır. Oluşan `assets/ze/` altındaki katmanlar
masaüstü derlemesine dahil edilir.

```sh
cargo test --release --locked --bin field ze::
cargo run --release --locked --bin field -- --scene ze-study
cargo run --release --locked --bin field -- --scene ze-demo
cargo run --release --locked --bin field -- --scene ze-grapple
```

`ze-study` on saniyelik bir turda bütün hareketleri gösterir.
`ze-demo` yedi saniyede her iki mankene dörder vuruş yapan antrenman örneğidir.
Komutlara `--bench --frames 600` veya `--bench --frames 420` ekleyerek
pencere açmadan çalıştırabilirsin.
