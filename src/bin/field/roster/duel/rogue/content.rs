//! Run data is independent of the combat clock and the rendering code.
use super::*;

pub const ROSTER: [Hero; 10] = [
    Kumbaba, Scorch, Abaraku, Colossus, Bekonto, StarBoy, Elder, Saya, Varek, Boran,
];
pub const KEYS: [&str; 10] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "B"];
pub const BIOS: [(&str, &str, &str); 10] = [
    (
        "Kum savaşçısı",
        "Koşarak güç biriktir.",
        "Sağ tıkla okları yansıt.",
    ),
    (
        "Alev büyücüsü",
        "Hareket ederken ateş et.",
        "Q ile meteor yağdır.",
    ),
    (
        "Boşluk ustası",
        "Yerde boşluk aç, C ile çek.",
        "Sağ tıkla boşluğu patlat.",
    ),
    (
        "Buz devi",
        "Boşluk tuşunu tut ve bırak.",
        "Havadayken sol tıkla dal.",
    ),
    (
        "Avcı",
        "1 / 2 / 3 ile oku değiştir.",
        "C ile köpeklerini yolla.",
    ),
    (
        "Yıldız savaşçısı",
        "Q ile yüksel ve nişan al.",
        "Sağ tıkla ışınını yükle.",
    ),
    (
        "Orman bekçisi",
        "Q ile iki fidan çağır.",
        "Sağ tıkla duvar ör.",
    ),
    (
        "Kızıl Kırlangıç",
        "Q ile yükselip sol tıkla dal.",
        "Hedef değiştirerek sek.",
    ),
    (
        "Canavar avcısı",
        "Sağ tıkla kırbacını döndür.",
        "C ile kazık saplayıp korun.",
    ),
    (
        "Fırtına devi",
        "E ile yakala, sol tıkla fırlat.",
        "R ile fırtına formuna geç.",
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Ram,
    Ibis,
    Spider,
    Maul,
    Moth,
    Keeper,
    Dancer,
    Bell,
}

pub const BESTIARY: [Kind; 8] = [Ram, Ibis, Spider, Maul, Moth, Keeper, Dancer, Bell];
impl Kind {
    pub fn id(self) -> &'static str {
        [
            "ram", "ibis", "spider", "maul", "moth", "keeper", "dancer", "bell",
        ][self as usize]
    }
    pub fn name(self) -> &'static str {
        [
            "KOÇBAŞ",
            "ÇATALGAGA",
            "İPLİKÇİ",
            "TOKMAKÇI",
            "YAS GÜVESİ",
            "KANDİLCİ",
            "ZİLBAZ",
            "SADA",
        ][self as usize]
    }
    pub fn boss(self) -> bool {
        matches!(self, Dancer | Bell)
    }
    pub fn hp(self) -> f32 {
        [84., 42., 42., 112., 54., 42., 360., 840.][self as usize]
    }
    pub fn speed(self) -> f32 {
        [105., 85., 100., 87., 139., 74., 135., 60.][self as usize]
    }
    pub fn reach(self) -> f32 {
        [390., 443., 375., 218., 420., 210., 409., 530.][self as usize]
    }
    pub fn size(self) -> f32 {
        [1.04, 1., 0.89, 1.08, 0.97, 0.99, 1.22, 1.42][self as usize]
    }
    pub fn height(self) -> f32 {
        [54., 74., 54., 85., 72., 68., 117., 151.][self as usize]
    }
    pub fn radius(self) -> f32 {
        [28., 16., 23., 26., 20., 17., 24., 47.][self as usize]
    }
    pub fn tint(self) -> Tint {
        match self {
            Ram => [255, 164, 92],
            Ibis => [255, 213, 110],
            Spider => [255, 81, 104],
            Maul => [255, 155, 64],
            Moth => [241, 126, 255],
            Keeper => [255, 190, 69],
            Dancer => [255, 105, 78],
            Bell => [255, 195, 74],
        }
    }
}

pub struct Room {
    pub title: &'static str,
    pub hint: &'static str,
    pub waves: &'static [&'static [Kind]],
    pub life: f32,
    pub attack: f32,
    pub elite: &'static [usize],
}
impl Room {
    pub fn count(&self) -> usize {
        self.waves.iter().map(|w| w.len()).sum()
    }
}
// Permanent indices are assigned in wave order. Boss reinforcements
// arrive on crossing half health, even if a large hit skips the cue.
pub const ROOMS: [Room; 10] = [
    Room {
        title: "İlk ıslık",
        hint: "Boynuzlardan yana kaç. İki okun arası güvenli.",
        waves: &[&[Ram, Ibis], &[Ibis, Ram]],
        life: 0.72,
        attack: 0.67,
        elite: &[],
    },
    Room {
        title: "Kızıl dikiş",
        hint: "İğneyi vur veya Koçbaş'ı ipe çek.",
        waves: &[&[Spider, Ram, Ram], &[Ram, Spider, Ram]],
        life: 0.8,
        attack: 0.75,
        elite: &[],
    },
    Room {
        title: "Boş merkez",
        hint: "Halkayı zıpla veya Tokmakçı'ya yaklaş.",
        waves: &[&[Maul, Ibis, Spider], &[Ibis, Maul, Ibis]],
        life: 0.88,
        attack: 0.8,
        elite: &[],
    },
    Room {
        title: "Taş nöbet",
        hint: "Koçbaş başka bir yaratığa çarparsa ikisi de düşer.",
        waves: &[&[Ram, Maul, Ibis], &[Ibis, Ram], &[Maul, Ram, Ibis]],
        life: 0.95,
        attack: 0.89,
        elite: &[],
    },
    Room {
        title: "Zilbaz",
        hint: "Zillerin arasından kaç. İkinci vuruşu izle.",
        waves: &[&[Dancer], &[Ibis]],
        life: 1.,
        attack: 1.,
        elite: &[],
    },
    Room {
        title: "Mor gölge",
        hint: "Gölgeden çık. Kandilci'yi diriltmeden önce vur.",
        waves: &[&[Moth, Keeper, Ram], &[Ram, Moth], &[Keeper, Ram, Moth]],
        life: 1.04,
        attack: 1.03,
        elite: &[3],
    },
    Room {
        title: "Kırık ilmek",
        hint: "Altın taçlı düşmanların ikinci saldırısı var.",
        waves: &[
            &[Spider, Ibis, Moth],
            &[Moth, Spider, Ibis],
            &[Ibis, Moth, Spider],
        ],
        life: 1.09,
        attack: 1.08,
        elite: &[1, 4, 7],
    },
    Room {
        title: "Sönmeyen fitil",
        hint: "Güve'yi fenerin üstüne indir. İki bağı da kes.",
        waves: &[
            &[Maul, Moth, Keeper],
            &[Moth, Maul, Moth],
            &[Keeper, Maul, Moth, Maul],
        ],
        life: 1.14,
        attack: 1.12,
        elite: &[2, 4, 6],
    },
    Room {
        title: "Son muhafızlar",
        hint: "Altın Koçbaş ıskalarsa aynı çizgiden geri döner.",
        waves: &[
            &[Ram, Spider, Maul, Ram],
            &[Maul, Spider, Ram, Maul],
            &[Spider, Ram, Maul, Ram],
        ],
        life: 1.18,
        attack: 1.18,
        elite: &[0, 5, 10],
    },
    Room {
        title: "Üçüncü çan",
        hint: "İki mührün arasında altın baklayı bırak ve çık.",
        waves: &[&[Bell], &[Moth, Moth]],
        life: 1.2,
        attack: 1.16,
        elite: &[],
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gift {
    Blade,
    Heart,
    Mail,
    Storm,
    Ash,
    Ward,
    Thorn,
    Feast,
}
pub const GIFTS: [Gift; 8] = [
    Gift::Blade,
    Gift::Heart,
    Gift::Mail,
    Gift::Storm,
    Gift::Ash,
    Gift::Ward,
    Gift::Thorn,
    Gift::Feast,
];
impl Gift {
    pub fn info(self) -> (&'static str, &'static str, &'static str, Tint) {
        match self {
            Self::Blade => (
                "Keskin çelik",
                "Tüm vuruşların",
                "%12 daha güçlü.",
                [255, 128, 95],
            ),
            Self::Heart => (
                "Kaya kalbi",
                "Azami canın %10 artar.",
                "Ek can dolu gelir.",
                [118, 229, 178],
            ),
            Self::Mail => ("Tunç zırh", "Aldığın hasar", "%8 azalır.", [254, 194, 108]),
            Self::Storm => (
                "Çatal şimşek",
                "Her 5. isabette yıldırım",
                "22 ek hasar verir.",
                [179, 152, 255],
            ),
            Self::Ash => (
                "Köz taşı",
                "Düşen rakipler yakına",
                "16 hasar saçar.",
                [255, 158, 78],
            ),
            Self::Ward => (
                "İlk ışık",
                "Her bölümün ilk",
                "darbesini engelle.",
                [128, 224, 255],
            ),
            Self::Thorn => (
                "Dikenli taç",
                "Sana vuran düşmana",
                "20 hasar geri yolla.",
                [190, 222, 123],
            ),
            Self::Feast => (
                "Can özü",
                "Hemen azami canının",
                "%28 kadarını iyileştir.",
                [87, 246, 196],
            ),
        }
    }
}
#[derive(Default, Copy, Clone)]
pub struct Build(pub [u8; 8]);
impl Build {
    pub fn stacks(self, g: Gift) -> f32 {
        self.0[g as usize] as f32
    }
    pub fn damage(self) -> f32 {
        1. + self.stacks(Gift::Blade) * 0.12
    }
    pub fn taken(self) -> f32 {
        1. - self.stacks(Gift::Mail) * 0.08
    }
    pub fn options(self, rng: &mut Rng, injured: bool) -> [Gift; 3] {
        let mut pool = GIFTS
            .into_iter()
            .filter(|&g| {
                self.stacks(g)
                    < match g {
                        Gift::Ward => 2.,
                        Gift::Mail => 4.,
                        Gift::Feast => {
                            if injured {
                                12.
                            } else {
                                0.
                            }
                        }
                        _ => 5.,
                    }
            })
            .collect::<Vec<_>>();
        std::array::from_fn(|_| pool.swap_remove(rng.below(pool.len())))
    }
}

/// Short enough to read while the corresponding animation plays.
pub(super) struct Guide {
    pub move_name: &'static str,
    pub counter: &'static str,
    pub variant: &'static str,
}
pub(super) const GUIDEBOOK: [Guide; 8] = [
    Guide {
        move_name: "Boynuz Darbesi",
        counter: "Boynuzlar inince yana kaç. Koçbaş'ı ipe veya başka bir yaratığa yönlendir.",
        variant: "Elit Koçbaş ıskalarsa aynı yoldan geri gelir.",
    },
    Guide {
        move_name: "Çifte Islık",
        counter: "İki atışın ortasından geç. Kumbaba sağ tıkla okları geri yollar.",
        variant: "Elit Çatalgaga aradaki boşluğa üçüncü bir ok atar.",
    },
    Guide {
        move_name: "Kızıl Dikiş",
        counter: "İpin üstünden zıpla veya iğnelerden birini vur. İp bir kez keser.",
        variant: "Elit İplikçi ilk ip sökülmezse dikine ikinci ip gerer.",
    },
    Guide {
        move_name: "Boş Merkez",
        counter: "Halkanın üstünden zıpla veya tokmağın dibine sığın. Dalga iğneleri söker.",
        variant: "Elit Tokmakçı'nın dalgası dış sınırdan geri döner.",
    },
    Guide {
        move_name: "Son İz",
        counter: "Mor gölgeden çık ve inişten sonra vur. Dalışı Kandilci'ye yönlendirebilirsin.",
        variant: "Elit Güve ilk dalıştan sonra ikinci bir gölge işaretler.",
    },
    Guide {
        move_name: "Can Fitili",
        counter: "Üç kıvılcım ulaşmadan feneri vur. Aksi halde bir düşman %35 canla geri döner.",
        variant: "Elit Kandilci iki fener yakar. Tek isabet ikisini de söndürür.",
    },
    Guide {
        move_name: "Kapan",
        counter: "İki zil arasındaki şeride dik koş. Ziller kenetlenince saldır.",
        variant: "Yarı canda kesik çizgilerle gösterilen ikinci vuruşu ekler.",
    },
    Guide {
        move_name: "Üçüncü Çan",
        counter: "Altın baklayı A ve B mühürleri arasına al. Şeritten çık. Sada zincirini kırsın.",
        variant: "Yarı canda bakla değişir. Kırılmazsa B mühründen bir halka yayılır.",
    },
];

/// AFOR's original skill names stay on the bar. The field guide and the
/// selector share the same Turkish instructions in AFOR's slot order.
pub(super) const SKILL_HELP: [[&str; 8]; 10] = [
    [
        "Koşarak güç biriktir. Havada altı bıçak at.",
        "Basılı tut ve karşıdan gelen oku geri gönder.",
        "Dönerek ilerle. Bu sırada hasar almazsın.",
        "Kum sütunlarını hedefin altında patlat.",
        "Gizlen. Kopyan ilk düşmana saldırır.",
        "Yakındaki düşmana beş kesik savur.",
        "Yön ver. Saldırarak veya zıplayarak çık.",
        "Havada tekrar basarak yüksel.",
    ],
    [
        "Üçlü seri için basılı tut.",
        "Hedefe nişan al. Yan atışlar içe kıvrılır.",
        "Temasta patlayan büyük bir alev topu at.",
        "Dört meteor indir ve yanmayı yenile.",
        "Öne lav dalgası ve taş dikenler yolla.",
        "Hazırlıkta yön ver. Yumruk hedefi deler.",
        "Hareket yönüne veya nişanına doğru atıl.",
        "Zıpla, sonra tekrar basılı tutarak uç.",
    ],
    [
        "Işınla yere boşluk aç. Yedi isabette sersemlet.",
        "Nişan aldığın boşluğu patlat.",
        "Düşmanları boşluklara çek.",
        "Dört saniyeliğine kalkan kazan.",
        "Işınını tekrarlayan bir gölge bırak.",
        "Yüksel ve alan ışını için sol tıkı tut.",
        "Nişan aldığın boşluğa ışınlan.",
        "Havada basılı tut. Boşluklar zıplamayı güçlendirir.",
    ],
    [
        "Seri için tut. Buz bloklarına vurarak fırlat.",
        "Omuz atarak rakiplerin arasından geç.",
        "Yeri işaretle ve yakındakileri kendine çek.",
        "Üç buz bloğu kaldır. Yumrukla fırlat.",
        "Kalkan al. Yumrukla dondur, tekrar basıp parçala.",
        "İleriye bir buz çatlağı gönder.",
        "WASD ile yön ver. Tekrar basarak dur.",
        "Yükle ve bırak. Havadayken sol tıkla dal.",
    ],
    [
        "Basılı tut. 1 zehir, 2 buz, 3 patlama.",
        "Basılı tutarak yayı ger ve bırak.",
        "Av için üç tazı gönder.",
        "İlk yakalanan düşmanı ağla sabitle.",
        "Yedi tuzak döşe. Bağları da sersemletir.",
        "Havada her yaylım için sol tıkla.",
        "WASD yönünde yuvarlan. Üç hakkın var.",
        "İkinci kez zıplamak için havada tekrar bas.",
    ],
    [
        "Basılı tutarak iki elden ateş et.",
        "Işını yükle ve fırlatmak için bırak.",
        "Işın, tekmen inene kadar hedefi tutar.",
        "Yere nişan al. Sağ tıkla havada kal.",
        "On foton gönder. Atılınca seri sürer.",
        "Işını isabet ettir ve dört darbe indir.",
        "WASD yönüne ışınlan. Işın yükü korunur.",
        "Havada tekrar basarak yukarı ışınlan.",
    ],
    [
        "Üçüncü vuruş tohum eker. Atılışla köklendir.",
        "Duvar ör. Dalları fırlatmak için tut.",
        "İki ısırgan çiçek dik.",
        "İki fidan çağır. Fareyle hedef göster.",
        "Düşmanı yakala. Tekrar basarak yanına git.",
        "Dev ağaç ve beş çiçekle düşmanları köklendir.",
        "WASD ile yön ver. Sol tıkla dal.",
        "Havada tekrar bas. WASD ile hızlan.",
    ],
    [
        "Tekme serisi için tut. Havada sol tıkla dal.",
        "Üç tüy fırlat. Havadayken geriye sek.",
        "Yerdeki rakipleri biç ve yavaşlat.",
        "Nişanına doğru yüksel, sol tıkla dal.",
        "Darbe gelmeden hemen önce bas ve karşıla.",
        "Düşmanı yakala. Duvara veya diğerlerine fırlat.",
        "WASD veya nişanınla atıl. İki hakkın var.",
        "Havada tekrar bas, süzül veya sol tıkla dal.",
    ],
    [
        "İki kırbaç vuruşundan sonra geniş savur.",
        "Kırbacı çevir. Tekrar basarak dur.",
        "Hedefe atıl, kazık sapla ve kalkan kazan.",
        "İşaretlediğin yere kutsal bir darbe indir.",
        "Şişe fırlat. Havada tekrar basıp parçala.",
        "Önündeki düşmanları mühürle. Çan sonra vurur.",
        "Havada da atılabilirsin. İki hakkın var.",
        "Havadayken ikinci kez zıpla.",
    ],
    [
        "Basılı tutarak üç yumrukluk seri vur.",
        "Önündeki düşmanları vur ve yavaşlat.",
        "Hedefe sıçra. İnişte düşmanları havaya kaldır.",
        "Yakındaki düşman başına daha güçlü kalkan al.",
        "Yakala. Sol tık veya E ile başkasına fırlat.",
        "Fırtınayı aç. C ve E daha hızlı dolar.",
        "Fare yönünde koş ve düşmanları savur.",
        "Zıpla. Nişan alıp tekrar basarak sıçra.",
    ],
];
