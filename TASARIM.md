# NexaStudio tasarım dili

Kaynak kod: `app/src/paint.rs` (renk, yazı, düğme), `titlebar.rs`, `status.rs`, `wallpaper.rs`.

## İlkeler
- Sade ve nötr: arayüz gri tonlarında kalır, renk yalnızca anlam taşıdığında kullanılır.
- Koyu tema varsayılan; her yeni parça açık temada da okunur olmalı.
- Renkler koddaki `Theme` alanlarından alınır, elle renk yazılmaz.

## Renkler
| Alan | Koyu | Açık | Kullanım |
|---|---|---|---|
| `bg` | #080809 | #E8E8ED | zemin |
| `panel` | #151517 | #F5F5F7 | kart, pencere, balon |
| `seg` | #232326 | #DCDCE1 | düğme, üzerine gelme, pencere kenarı |
| `line` | #242427 | #D6D6DC | ince ayraç |
| `text` | #F2F2F3 | #1D1D1F | yazı, simge |
| `mute` | #98989D | #5F5F64 | açıklama |
| `primary` / `on_primary` | açık / koyu | koyu / açık | ana düğme, seçili çerçeve |

Vurgu: kırmızı #D9776F (hata, kapat), bej #D6BA94 (şarj, ışık), yeşil #83AC91 (açık anahtar).

## Yazı
Segoe UI (yoksa gömülü Inter). Pencere başlığı 22 kalın, sayfa başlığı 20 kalın, metin 15–16, açıklama 13.

## Ölçüler
- Yuvarlatma: pencere 22, kart ve kutu 14, menü öğesi 12, hap düğme = yüksekliğin yarısı.
- Boşluk: kutular arası 20, pencere iç boşluğu 30.
- Başlık çubuğu 48; simge alanı 36×36, çizgi kalınlığı 1,6–1,8.

## Parçalar
- **Düğme:** `paint::button` (basınca %7 küçülür). Anahtar: `paint::switch`.
- **Balon:** `panel` zemin, `seg` kenar, 0,18 sn yumuşak aşağı iniş. Kısa tek cümle.
- **Ortadaki pencere:** arka plan karartılır, sağ üstte ✕, Esc ve dışarı tıklama kapatır (güncelleme penceresi hariç: o kapatılamaz).
- **Seçili resim:** 2 px `primary` çerçeve ve sağ altta onay işareti.

- **Duvar kâğıdı:** üzerinde hafif perde; başlık çubuğunda aynı resmin buzlu ve daha koyu (açık temada daha beyaz) parçası.

- **İç kartlar:** `t.card` ile boyanır (ayarlanabilir saydamlık); açılır pencere ve balonlar `t.panel` ile opak kalır.

## Yazım
Türkçe, kısa ve düz. Kullanıcıya teknik terim yerine yaptığı iş söylenir.
