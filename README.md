<div align="center">

  <img src="assets/nexapad-banner.png" alt="Nexapad RMK — 17 tuşlu makropad ve NexaStudio kontrol uygulaması" width="100%">

  <h3>Küçük pad. Kendi akışın.</h3>

  <p>
    <strong>Nexapad RMK</strong>, 17 tuşlu Nexapad makropad için geliştirilen Rust (RMK) tabanlı firmware ve Windows kontrol uygulamasıdır (<strong>NexaStudio</strong>).<br>
    Tuşlarını, katmanlarını, makrolarını ve tuş başına ARGB ışıklarını tek yerden düzenle; Lua eklentileriyle kendi iş akışına bağla.
  </p>

  <p>
    <a href="https://github.com/mogretmen8888/nexapad-rmk/releases/latest"><strong>İndir (v1.21.0)</strong></a> ·
    <a href="#özellikler">Özellikler</a> ·
    <a href="#ekran-görüntüleri">Görseller</a> ·
    <a href="#kurulum">Kurulum</a> ·
    <a href="#eklentiler">Eklentiler</a> ·
    <a href="#geliştirme">Geliştirme</a>
  </p>

</div>

---

## Özellikler

| Özellik | Açıklama |
|---|---|
| **Tuş Düzeni & Katmanlar** | 17 fiziksel tuşu yeniden ata, 4 katman (Ana + Layer 1–3) arasında anında geçiş yap. Transparan (`Trns`) tuşlarla alt katmanı soluk ve salt okunur gör. |
| **Canlı 3D Önizleme** | 4x kenar yumuşatmalı 3D pudding makropad görünümü. Pad'de bastığın tuşlar ve aktif katman ışıkları arayüzde canlı olarak yansır. |
| **RGB & Efektler** | Her katmana ve her tuşa özel ARGB aydınlatma, favori renk/parlaklık/hız slotları, çoklu tuş seçimi (`Ctrl`/`Shift` + tık) ve yumuşak geçişli efektler. |
| **Makrolar** | Sürükle-bırak adım kartlarıyla (`M0–M11`) veya ham metin olarak düzenlenebilen makrolar. |
| **Tuş Testi** | Onaysız hızlı giriş, keymap kilidi ve anlık tuş basış geri bildirimi. |
| **Lua Eklentileri** | Lua 5.4 ile derleme gerektirmeden kendi eylemlerini yaz; gerçek özel tuşlarla (`User0–31`) doğrudan uygulamaya bağla. |
| **Güncelleme** | SHA-256 doğrulamalı uygulama ve firmware güncelleme kontrolü (Ayarlar'dan tek tıkla). |

---

## Ekran Görüntüleri

<div align="center">
  <img src="assets/ss-keymap.png" alt="Keymap ve 3D makropad ekranı" width="49%">
  <img src="assets/ss-macros.png" alt="Makro düzenleme ekranı" width="49%">
</div>
<p align="center">
  <sub><b>Sol:</b> Keymap &amp; Katman Yönetimi · <b>Sağ:</b> Sürükle-Bırak Makro Düzenleyici</sub>
</p>

<br>

<div align="center">
  <img src="assets/ss-lighting.png" alt="RGB ve Lighting ayarları" width="49%">
  <img src="assets/ss-tester.png" alt="Tuş testi ekranı" width="49%">
</div>
<p align="center">
  <sub><b>Sol:</b> Katman Bazlı RGB &amp; Efektler · <b>Sağ:</b> Canlı Tuş Testi &amp; Keymap Kilidi</sub>
</p>

---

## Kurulum

1. [En son sürümü aç](https://github.com/mogretmen8888/nexapad-rmk/releases/latest) ve Windows kurulum paketini indir.
2. Kurulumu çalıştırıp Nexapad'i USB üzerinden bilgisayara bağla.
3. NexaStudio üzerinden tuşlarını, katmanlarını ve ışıklarını düzenle.

> **Firmware 1.6.0'a ilk geçiş:** `BOOTSEL` basılıyken cihazı USB'ye tak ve `nexapad-4x5-firmware-1.6.1.uf2` dosyasını `RPI-RP2` sürücüsüne kopyala. Sonraki güncellemeler doğrudan uygulamadan yapılabilir.  
> Pin şeması ve ek notlar sürüm paketindeki `BENI-OKU` dosyasında yer alır.

---

## Sürüm Notları

### v1.21.0 *(Güncel)*

- Arka plan için "Üret" bölümü ve 12 yeni hazır tasarım.

### v1.20.2

- İç kartlar için saydamlık ayarı eklendi.

### v1.20.1

- Arka plan resmi başlık çubuğunu da kaplıyor (buzlu).
- Arka plan için bulanıklık ayarı eklendi.

### v1.20.0

- Arka plan resmi: hazır arka planlar, kendi fotoğrafların ve tema seçimi (başlık çubuğundaki resim simgesi).
- Tasarım dili belgesi eklendi (TASARIM.md).

### v1.19.5

- NexaPad 4x5 firmware 1.6.1: UF2 sonrası takıp çıkarmadan tanınır.
- USB simgesi yenilendi, sağ üstteki "Bağlı" yazısı kaldırıldı.

### v1.19.4

- Başlık çubuğuna bağlantı ve şarj simgeleri eklendi.

### v1.19.3

- NexaPad 3x6 firmware 1.0.2: UF2 sonrası USB takıp çıkarmadan tanınması için otomatik reset.

### v1.19.2

- 3x6: encoder'a tıklayınca sola/sağa çevirme atamaları çıkıyor.
- Ayarlarda açık olan pad'in yazılım sürümü görünüyor.
- Açık pad çıkarılınca giriş ekranına dönülüyor.

### v1.19.1

- NexaPad 3x6 firmware 1.0.1: F15 yerine BOOTSEL tuşu.
- NexaPad 3x6 bağlıyken uygulamanın kapanması düzeltildi.

### v1.19.0

- NexaPad 3x6 firmware eklendi (ayrı USB kimliği 0x4E51, KY-040 encoder).
- Uygulamada 3x6 encoder sol üste alındı.

### v1.18.10

- Açılışta çıkan siyah pencerenin nedeni giderildi.

### v1.18.9

- Windows ile gizli başlayınca pencerenin siyah açılması düzeltildi.

### v1.18.8

- Logo değiştirince sabitlenen görev çubuğu ve kısayol ikonları da güncelleniyor.

### v1.18.7

- Logo değiştirince görev çubuğundaki ikon da değişiyor.

### v1.18.6

- Tester menüsüne geçiş animasyonu eklendi.

### v1.18.5

- Ayarlar ekranı ikiye bölündü: solda ayarlar, sağda pluginler.

### v1.18.4

- Güncelleme inince ekranın ortasında "Yeniden başlat" penceresi açılıyor.

### v1.18.3

- Uygulamanın adı NexaStudio oldu; NexaPad 5x4 artık NexaPad 4x5.
- NexaPad 3x6 desteği (sağ üstte encoder). 3x6 firmware henüz yok.
- Giriş ekranı yalnızca bağlı cihazları gösteriyor.

### v1.18.2
- "Bağlı" yazısının pencere kenarında kesilmesi düzeltildi.
- README görselleri yenilendi ve yükleme betiği yeni görsellerle çalışacak şekilde düzeltildi.
- Firmware değişmedi (`1.6.0`).

<details>
<summary><b>Önceki sürümleri göster (v1.8.1 – v1.18.1)</b></summary>
<br>

- **v1.18.1:** Koyu temada yeni renk tonları (zemin, üst bar, paneller ve kontroller) ve panellere ince kenarlık.
- **v1.18.0:** Tuş testinde keymap kilidi düğmeyle açılabiliyor.
- **v1.17.0:** Yeni **NexaStudio** giriş ekranı ve özel başlık çubuğu; üst menüye geçiş; 4x kenar yumuşatmalı 3D görünüm; Lighting'e ikinci favori sırası, çoklu tuş seçimi ve varsayılan efekt hızları; canlı katman izleme; `User0–31` gerçek özel plugin tuşları; tepsi/simge durumunda düşük kaynak kullanımı ve Ayarlar'da 3 logo seçeneği. (**Firmware 1.6.0** gerektirir.)
- **v1.15.0:** Her katmana ayrı ışık, "sadece dolu tuşları yak" seçeneği ve yumuşak renk geçişi. (Firmware 1.4.0)
- **v1.14.0:** Makrolarda ham metin ve sürükle-bırak sıralama, Lighting favorileri, 0–100 hız/parlaklık ölçeği.
- **v1.13.1:** Arayüz tamamen Rust (`egui`) ile v17 (Pudding) tasarımında baştan yazıldı; kaydırılabilir makro sekmeleri, canlı tuş animasyonu.
- **v1.11.0:** `M0, M1…` makro sekmeleri, yaylı basılma efekti ve sıklaştırılmış tuş listeleri.
- **v1.10.0:** Eğik 3D pudding görünümü ve tek tıkla tema değişimi.
- **v1.9.0:** SHA-256 doğrulamalı tek tıkla uygulama ve firmware güncelleme.
- **v1.8.1:** Makro yazma hızı artırıldı (Firmware 1.2.1).

Tüm detaylı değişiklik geçmişi için [DEGISIKLIK.txt](DEGISIKLIK.txt) dosyasına bakabilirsin.

</details>

---

## Eklentiler

Eklentiler **Lua 5.4** ile yazılır ve derleme gerektirmeden uygulamanın eklenti klasörüne eklenebilir. Her eklenti `plugin.toml` içinde eylem ve ayarlarını tanımlar; `main.lua` içinde `on_action(id)` ile bu eylemleri işler.

Örnekler ve biçim detayları için [Plugin Rehberi](app/PLUGIN_REHBERI.md) dosyasını incele.

---

## Geliştirme

```sh
# Kaynakları hazırlama (kök dizinde)
sh setup.sh

# Windows uygulamasını derleme
cd app
cargo build --release

# Firmware derleme
cd firmware
cargo build --release