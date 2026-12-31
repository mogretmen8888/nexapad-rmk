<div align="center">

<img src="assets/nexapad-hero.svg" alt="Nexapad RMK — kompakt makropad ve kontrol arayüzü" width="100%">

### Küçük pad. Kendi akışın.

**Nexapad RMK**, 17 tuşlu Nexapad makropad için geliştirilen firmware ve Windows kontrol uygulamasıdır. Tuşlarını, katmanlarını, makrolarını ve ışıklarını tek yerden düzenle; Lua eklentileriyle kendi iş akışına bağla.

[İndir](https://github.com/mogretmen8888/nexapad-rmk/releases/latest) · [Kurulum](#kurulum) · [Özellikler](#özellikler) · [Geliştirme](#geliştirme)

</div>

---

## Nexapad’ini kendine göre ayarla

| | |
|---|---|
| **Tuş düzeni** | 17 fiziksel tuşu yeniden ata, 4 katman arasında geçiş yap. |
| **Makrolar** | Tek tuşla tekrarlanan kısayolları ve işlerini çalıştır. |
| **RGB** | Tuş başına ARGB rengini seç, animasyonları düzenle. |
| **Tuş testi** | Pad’de bastığın tuşları uygulama içinde anında gör. |
| **Lua eklentileri** | Kendi eylemlerini yaz, Nexapad tuşlarına bağla. |
| **Güncelleme** | Uygulama güncellemelerini Ayarlar bölümünden kontrol et. |

## Uygulamadan bir görünüm

Nexapad RMK 1.8.0’ın tuş düzenleme ekranı. Katman seçimi üstte, makropad eşlemesi ortada; atanabilir tuş kodları altta. Uygulama arayüzü yeni sürümlerde değişebilir.

<p align="center">
  <img src="assets/nexapad-rmk-1.13.1.png" alt="Nexapad RMK 1.13.1 tuş düzenleme ekranı" width="100%">
</p>

## Sürüm hakkında

### v1.18.1

- Koyu temada yeni renk tonları: zemin, üst bar, paneller ve kontroller.
- Panellere ince kenarlık eklendi.
- Firmware değişmedi (1.6.0).

### v1.18.0

- Tuş testinde keymap kilidi artık düğmeyle açılabiliyor.

### v1.17.0

- Özel başlık çubuğu: NEXASTUDIO giriş ekranını açar; yeni sürüm, tema, ışık, ayarlar ve pencere düğmeleri çubukta.
- Tuş testine onaysız girilir; keymap kilidi ayrı düğmeyle açılır.
- Üst menü: Keymap, Macros, Lighting, Tester, Ayarlar; soldaki menü kaldırıldı.
- Save + Load ve Pluginler Ayarlar'a taşındı.
- Alt katmandan gelen (Trns) tuş yazıları daha koyu.
- Tepsi ikonuna tek tık uygulamayı açar.
- Transparan (Trns) tuşta alt katmandaki tuş soluk ve salt okunur görünür.
- Pad voltajı Ayarlar'a taşındı; bağlantı durumu noktasıyla tema düğmesinin altında.
- 3D pad için 4x kenar yumuşatma (desteklemeyen ekran kartında kapalı açılır).
- Yeni giriş ekranı: ortada cihaz kartı ve bağlantı durumu; üstüne gelince cihaz hafifçe kalkıyor, tıklayınca uygulama açılıyor.
- Giriş ekranında tema ve Ayarlar düğmeleri; güncelleme varsa sürüm notlarını gösteren "Yeni sürüm" penceresi.
-
- Renk çarkının altına ikinci favori sırası eklendi (renk ve parlaklık). Üstteki favori açıklaması kaldırıldı.
- Tuş başına modda Ctrl/Shift + tık ile birden fazla tuş seçilebiliyor; seçili tuşların ışığı kapatılabiliyor.
- Her efektin varsayılan hızı var: nefes 19, gökkuşağı 19, renk döngüsü 12, basınca parla 12, yılan 5. Elle ayarlanan hız efekt için hatırlanıyor.
- Önizlemede %0 parlaklık, nefesin sönük anı ve "Kapalı" artık aynı görünüyor; geçiş yumuşak.
- Lighting: "Genel renk / Seçili tuş" düğmesi kalktı; Tuş başına efektinde renk seçili tuşlara uygulanıyor.
- Kapalı efektinde kaydırıcılar, tek renk ve tuş başınada hız gizli; basınca parlada "Parlama süresi".
- Uygulama padde etkin katmanı canlı izliyor; pad görünümü o katmanın ışığını gösteriyor.
- Katman geçişi hızlandı: pad değişimi uygulamaya anında bildiriyor, tutma süresi 150 ms, ışık geçişi 40 ms.
- Tepside ya da simge durumundayken çizim ve pad yoklaması yapılmıyor.
- Ayarlar'da üç logodan biri seçilebiliyor (pencere ve tepsi ikonu).
- Plugin eylemleri gerçek özel tuş (User0-31): bilgisayara tuş gitmiyor, pad uygulamaya doğrudan haber veriyor.
- Firmware 1.6.0: yeni UF2'yi yüklemek gerekiyor. Plugin tuşlarını yeniden atamak gerekiyor.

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
- **Firmware 1.6.0’a geçiş için bir kez elle yükleme gerekir:** BOOTSEL basılıyken USB’ye tak ve `nexapad-rmk-firmware-1.6.0.uf2` dosyasını `RPI-RP2` sürücüsüne kopyala. Sonraki firmware güncellemeleri uygulamadan yapılabilir.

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

Kurulum, sürüm ve firmware notları için [BENI-OKU](dagitim/BENI-OKU-1.18.1.txt) ile [değişiklik günlüğünü](DEGISIKLIK.txt) incele.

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

