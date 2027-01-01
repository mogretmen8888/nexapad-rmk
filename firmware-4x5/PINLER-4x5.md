# NexaPad 4x5 pin bilgileri

Kart: Raspberry Pi Pico (RP2040). "Pin" = fiziksel bacak numarası, "GP" = GPIO adı.

| Bağlantı | Pin | GP |
|---|---|---|
| LED verisi (17 LED) | 1 | GP0 |
| Satır 0 | 2 | GP1 |
| Satır 1 | 4 | GP2 |
| Satır 2 | 5 | GP3 |
| Satır 3 | 6 | GP4 |
| Satır 4 | 7 | GP5 |
| Sütun 0 | 25 | GP19 |
| Sütun 1 | 24 | GP18 |
| Sütun 2 | 22 | GP17 |
| Sütun 3 | 21 | GP16 |

- Matris diyotsuz. 2u tuşlar (satır, sütun): Num+ (2,3), Num Enter (4,3), IŞIK (4,1).
- LED sırası (satır,sütun): (0,0) (0,1) (0,2) (0,3) (2,3) (1,2) (1,1) (1,0) (2,0) (2,1) (2,2) (3,2) (3,1) (3,0) (4,1) (4,2) (4,3)
- Parlaklık üst sınırı: 255 üzerinden 100.
- Voltaj ölçümü: GP29 (Pico üzerinde dahili, kablo gerekmez).
- USB ürün kimliği (PID): 0x4E50
- Firmware: nexapad-4x5-firmware-1.6.1.uf2
- Yükleme: BOOTSEL basılıyken USB tak, UF2 dosyasını RPI-RP2 sürücüsüne kopyala.
