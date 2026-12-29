<div align="center">

<img src="assets/nexapad-hero.svg" alt="Nexapad RMK — ışıklı 17 tuşlu makropad ve Windows uygulaması" width="100%">

**17 tuş. 4 katman. Tamamen kendi akışın.**

Nexapad RMK; tuş eşleme, makro, RGB aydınlatma ve Lua eklentilerini tek Windows uygulamasında birleştirir.

![Sürüm 1.16.0](https://img.shields.io/badge/s%C3%BCr%C3%BCm-1.16.0-8B77FF?style=for-the-badge)
![Windows](https://img.shields.io/badge/platform-Windows-35D7E8?style=for-the-badge&logo=windows&logoColor=white)
![RP2040](https://img.shields.io/badge/cihaz-RP2040-FF4FA3?style=for-the-badge)

[⬇️ Son sürümü indir](https://github.com/mogretmen8888/nexapad-rmk/releases/latest) · [Özellikler](#özellikler) · [Kurulum](#kurulum) · [Eklenti rehberi](app/PLUGIN_REHBERI.md)

</div>

---

## Özellikler

<table>
<tr>
<td width="50%"><strong>⌨️ Tuşlarını şekillendir</strong><br>17 fiziksel tuşa istediğin işlevi ata; 4 katman arasında geçiş yap. Tuşa bastığında uygulamada anında gör.</td>
<td width="50%"><strong>🌈 RGB ışığı kişiselleştir</strong><br>Katmana ve tuşa göre renk seç; nefes, gökkuşağı, renk döngüsü, basınca parla ve yılan efektlerini ayarla.</td>
</tr>
<tr>
<td width="50%"><strong>⚡ Makroları tek tuşa bağla</strong><br>M0–M11 makrolarını adım adım düzenle, sırala ve Nexapad tuşlarına ata.</td>
<td width="50%"><strong>🧩 Lua ile genişlet</strong><br>Lua 5.4 eklentileriyle kendi eylemlerini ve iş akışlarını ekle.</td>
</tr>
</table>

## Uygulamadan kısa tur · v1.16.0

<p align="center">
  <img src="assets/nexapad-rmk-v1.16-demo.gif" alt="Nexapad RMK 1.16.0 uygulamasında Keymap, Lighting ve Macros ekranları" width="100%">
</p>

<p align="center"><sub>Gerçek 1.16.0 uygulama görüntüleri: Keymap · Lighting · Macros</sub></p>

<details>
<summary>Her ekranı ayrı ve tam boy aç</summary>

<p align="center"><a href="assets/nexapad-rmk-1.16.0.png"><img src="assets/nexapad-rmk-1.16.0.png" alt="Nexapad RMK 1.16.0 Keymap ekranı" width="100%"></a><br><sub>Keymap · tuş eşleme ve 4 katman</sub></p>
<p align="center"><a href="assets/nexapad-rmk-1.16-lighting.png"><img src="assets/nexapad-rmk-1.16-lighting.png" alt="Nexapad RMK 1.16.0 Lighting ekranı" width="100%"></a><br><sub>Lighting · renk çarkı ve animasyon efektleri</sub></p>
<p align="center"><a href="assets/nexapad-rmk-1.16-macros.png"><img src="assets/nexapad-rmk-1.16-macros.png" alt="Nexapad RMK 1.16.0 Macros ekranı" width="100%"></a><br><sub>Macros · adımlı makro düzenleyici</sub></p>

</details>

---

## Sürüm hakkında

### v1.16.0

- Renk çarkının altına ikinci favori sırası eklendi (renk ve parlaklık). Üstteki favori açıklaması kaldırıldı.
- Tuş başına modda Ctrl/Shift + tık ile birden fazla tuş seçilebiliyor; seçili tuşların ışığı kapatılabiliyor.
- Her efektin varsayılan hızı var: nefes 19, gökkuşağı 19, renk döngüsü 12, basınca parla 12, yılan 5. Elle ayarlanan hız efekt için hatırlanıyor.
- Önizlemede %0 parlaklık, nefesin sönük anı ve "Kapalı" artık aynı görünüyor; geçiş yumuşak.
- Lighting: "Genel renk / Seçili tuş" düğmesi kalktı; Tuş başına efektinde renk seçili tuşlara uygulanıyor.
- Kapalı efektinde kaydırıcılar, tek renk ve tuş başınada hız gizli; basınca parlada "Parlama süresi".
- Uygulama padde etkin katmanı canlı izliyor; pad görünümü o katmanın ışığını gösteriyor.
- Katman geçişi hızlandı: pad değişimi uygulamaya anında bildiriyor, tutma süresi 150 ms, ışık geçişi 40 ms.
- Firmware 1.5.0: yeni UF2'yi yüklemek gerekiyor.

### v1.15.0

- Her katmana ayrı ışık: Lighting sayfasında Ana / Layer 1-3 seçicisi. Katman renkleri pad'e yazılıyor, uygulama kapalıyken de çalışıyor.
- Katmanda "sadece dolu tuşları yak" seçeneği.
- Katman değişince yumuşak renk geçişi.
- Firmware 1.4.0: katman ışığı için UF2'yi bir kez yüklemek gerekiyor. Tuşlar ve makrolar silinmiyor.

### v1.14.0

- Makrolar ham metin olarak düzenlenebiliyor; adımlar sürükleyip bırakarak sıralanabiliyor.
- Lighting sayfasına favoriler eklendi: renk, parlaklık ve hız kaydediliyor. Silme onaylı (sağ tık, sonra ×).
- Parlaklık ve animasyon hızı 0-100 arasında gösteriliyor, favori değiştirince kayarak geçiyor.
- Seçili tuş kartındaki LED renk kodu kaldırıldı.
- Tuş testindeki keymap kilidi arayüzden bağımsız yenileniyor ve kilit durumu ekranda yazıyor.
- Boş (siyah) arka plana tıklayınca tuş seçimi kalkıyor.
- Firmware değişmedi (1.3.0).

### v1.13.1

- Makro sekmeleri artık sıkışık değil; fare tekerleğiyle yana kaydırılıyor.
- Arayüz v17 (Pudding) tasarımıyla baştan yazıldı; tamamen Rust (egui): 3D macropad, sol menü, kayan paneller, yeni ayar ve plugin sayfaları.
- Padde basılan tuş ekrandaki macropad üzerinde de animasyonla basılıyor.
- Pluginler tek tek açılıp kapatılabiliyor.
- Firmware değişmedi (1.3.0).

### v1.11.0

- Makro ekranı: üstte M0, M1… sekmeleri, altında düzenlenebilir adım kartları.
- Tuş listeleri sıklaştırıldı; açıklama tuşun üstüne gelince görünüyor.
- Tuşlara yaylı basılma efekti eklendi, uzun tuş adları alt satıra geçiyor.
- Firmware değişmedi.

### v1.10.0

- Yeni arayüz: siyah / açık gri tema, üstte sekmeli menü, solda katmanlar, sağda seçili tuş bilgisi.
- Pad eğik 3D görünümde; pudding tuşların yanları LED renginde.
- Üst çubuktan tek tıkla tema değiştirilir.
- Firmware değişmedi (1.3.0).

### v1.9.0

- Ayarlar’daki tek düğmeyle hem uygulama hem pad firmware’i güncellenebilir. İndirilen dosyalar yazılmadan önce SHA-256 ile doğrulanır.
- Sürüm kartında bağlı pad’in firmware sürümü de gösterilir.
- **Firmware 1.5.0’a geçiş için bir kez elle yükleme gerekir:** BOOTSEL basılıyken USB’ye tak ve `nexapad-rmk-firmware-1.5.0.uf2` dosyasını `RPI-RP2` sürücüsüne kopyala. Sonraki firmware güncellemeleri uygulamadan yapılabilir.

### v1.8.1

- Makrolarda metin yazma hızı artırıldı.
- Firmware 1.2.1 güncellendi. Uygulama içi güncelleme firmware’i yüklemez; firmware’i paket içindeki `.uf2` dosyasıyla ayrıca güncelle.

## Kurulum

1. [En son sürümü aç](https://github.com/mogretmen8888/nexapad-rmk/releases/latest) ve Windows kurulum paketini indir.
2. Kurulum dosyasını çalıştırıp Nexapad’i USB üzerinden bilgisayara bağla.
3. Uygulamadan tuşlarını ve katmanlarını düzenle.

Firmware’i elle yüklemen gerekiyorsa ilgili sürümün `.uf2` dosyasını kullan. Bağlantı pinleri ve yükleme adımları sürüm paketindeki `BENI-OKU` dosyasında yer alır. Firmware yüklerken yalnızca Nexapad’in donanımına uygun dosyayı kullan.

## Eklentiler

Eklentiler Lua 5.4 ile yazılır ve derleme gerektirmeden uygulamanın eklenti klasörüne eklenebilir. Her eklenti `plugin.toml` içinde eylem ve ayarlarını tanımlar; `main.lua` içinde `on_action(id)` ile bu eylemleri işler.

Örnekler ve eklenti biçimi için [Plugin Rehberi](app/PLUGIN_REHBERI.md) dosyasına bak.

## Geliştirme

Kaynakları hazırlamak için kök dizinde:

```sh
sh setup.sh
```

Windows uygulamasını derlemek için:

```sh
cd app
cargo build --release
```

Firmware’i derlemek için:

```sh
cd firmware
cargo build --release
```

Kurulum, sürüm ve firmware notları için [BENI-OKU](dagitim/BENI-OKU-1.16.0.txt) ile [değişiklik günlüğünü](DEGISIKLIK.txt) incele. V17 geçişinde uyumluluk için [Vibe Code rehberi](VIBE_CODE_V17_GECIS_REHBERI.md) dosyasını oku.

## Donanım

- 17 tuşlu Nexapad makropad
- Raspberry Pi Pico / RP2040
- USB bağlantısı

## Katkı

Hata bildirmek veya fikir paylaşmak için [Issue aç](https://github.com/mogretmen8888/nexapad-rmk/issues). Kod katkıları için pull request gönderebilirsin.

---

<div align="center">
<sub>Nexapad RMK · Kendi tuşların, kendi akışın.</sub>
</div>
