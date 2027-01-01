# NexaPad 3x6 pin bilgileri

Kart: Raspberry Pi Pico (RP2040). "Pin" = fiziksel bacak numarası, "GP" = GPIO adı.

| Bağlantı | Pin | GP |
|---|---|---|
| LED verisi (17 LED) | 1 | GP0 |
| Satır 0 | 2 | GP1 |
| Satır 1 | 4 | GP2 |
| Satır 2 | 5 | GP3 |
| Sütun 0 | 6 | GP4 |
| Sütun 1 | 7 | GP5 |
| Sütun 2 | 25 | GP19 |
| Sütun 3 | 24 | GP18 |
| Sütun 4 | 22 | GP17 |
| Sütun 5 | 21 | GP16 |
| Encoder A | 9 | GP6 |
| Encoder B | 10 | GP7 |
| Encoder C (orta bacak) | 8 veya 13 | GND |
| Encoder anahtar 1 | 11 | GP8 |
| Encoder anahtar 2 | 8 veya 13 | GND |

Encoder: PCB'siz 5 bacaklı (EC11), VCC yok. Üçlü tarafta A, C, B; ikili tarafta basma anahtarı. Direnç gerekmez (dahili pull-up).

- Matris diyotsuz. Encoder sol arkada, matriste (0,0) yerinde; altında LED yok.
- BOOTSEL tuşu: satır 2, sütun 2 (eski F15). Basınca kart UF2 yükleme moduna geçer.
- LED sırası: 1. sıra soldan sağa (encoder yanından, 5 LED), 2. sıra sağdan sola, 3. sıra soldan sağa.
- Parlaklık üst sınırı: 255 üzerinden 100.
- Voltaj ölçümü: GP29 (dahili).
- Encoder: sağa ses aç, sola ses kıs; 8 geçiş = 1 birim.
- USB ürün kimliği (PID): 0x4E51
- Firmware: nexapad-3x6-firmware-1.0.2.uf2
