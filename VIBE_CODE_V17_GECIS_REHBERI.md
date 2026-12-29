# Nexapad RMK V17 / v1.17.0 geçiş rehberi

Bu dosyayı Nexapad RMK üzerinde çalışacak kodlama AI’sına görevle birlikte ver. Hedef, v1.16.0 tabanından yeni V17 / v1.17.0 çalışmasına geçerken çalışan özellikleri, kullanıcı ayarlarını ve firmware uyumunu korumaktır. İstenen işi küçük ve doğrulanabilir değişikliklerle tamamla.

## Başlamadan önce

- `git status` ile mevcut değişiklikleri incele; kullanıcı değişikliklerini ezme veya temizleme.
- Önce `VIBE_CODE_SURUM_KURALLARI.md`, `README.md`, `DEGISIKLIK.txt`, `OKU.md`, `app/PLUGIN_REHBERI.md`, iki `Cargo.toml` dosyası, `dagitim/firmware.json` ve ilgili kaynak kodunu oku.
- Mevcut temel: Windows masaüstü uygulaması Rust + egui/eframe ile yazılmış, eklentiler Lua 5.4 kullanıyor. Uygulama paketi v1.16.0; `dagitim/firmware.json` v1.5.0 firmware’ini işaret ediyor. Firmware sürümünü uygulama sürümüyle aynıymış gibi değiştirme.
- Önce mevcut davranışın nerede işlendiğini takip et. Bir ekranın görünüşünü değiştirirken veri akışını, kaydetme biçimini ve cihaz protokolünü de kontrol et.
- Belirsiz bir istek donanım protokolünü, kayıt biçimini, tuş eşlemesini veya kullanıcının mevcut ayarlarını değiştirmeyi gerektiriyorsa tahmin etme; önce kullanıcıdan karar iste.

## Korunması gereken davranışlar

### Tuşlar ve katmanlar

- Nexapad’in 17 fiziksel tuşu ve 4 katmanı vardır. Mevcut tuş kimlikleri, fiziksel yerleşim, uzun tuşlar ve katman davranışı firmware ile eşleşmelidir.
- Tuş eşleme, tuş seçimi, çoklu seçim, canlı tuş testi, katman değişimi ve cihazdan gelen etkin katman bilgisini bozma.
- Eski kullanıcı eşlemelerini yeni sürüme taşırken eski yapılandırmaları okuyabil. Yeni alanlar için geriye uyumlu varsayılanlar kullan.

### Makrolar

- M0–M11 yuvalarını, adım sırasını ve mevcut adım türlerini koru: metin yazma, basma/bırakma ve bekleme adımları.
- Makroyu düzenleme, sıralama, cihazdan okuma/yazma ve tuşa atama akışını tek tek kontrol et.
- Kullanıcının makro içeriğini örnek veriyle değiştirme, temizleme veya loglara dökme. Ekran görüntüsü hazırlarken kişisel metin görünüp görünmediğini kontrol et.

### Aydınlatma

- Kapalı, tek renk, tuş başına, nefes, gökkuşağı, renk döngüsü, basınca parla ve yılan efektlerini; parlaklık, hız, katman seçimi ve favorileri koru.
- Efekt hızlarının ve favori renk/parlaklık değerlerinin mevcut kaydedilme davranışını sürdür. Önizleme ile gerçek cihaz çıktısı aynı sonucu göstermeli.
- Görsel yenileme sırasında firmware’e yazılan alanların adını, sırasını veya anlamını değiştirme.

### Eklentiler, cihaz ve güncelleme

- Lua 5.4 eklenti API’sini, `plugin.toml` / `main.lua` yapısını ve mevcut eklentilerin çalışmasını koru.
- USB bağlantısı, RMK/Rynk mesajları, tuş olayları, katman bildirimi ve firmware yükleme yolunu değiştirmeden önce hem uygulama hem firmware tarafını incele.
- Uygulama/firmware güncelleyicisinin mevcut indirme, SHA-256 doğrulama ve hata gösterme adımlarını koru. Firmware güncellemesini kullanıcıya haber vermeden tetikleme.
- RP2040 firmware’ini veya donanıma yazmayı gerektiren işlemleri kullanıcı açıkça istemeden başlatma.

## Değişiklik yapma biçimi

1. İstenen ekran veya özelliği belirle; yalnızca gerekli dosyalarda küçük değişiklik yap.
2. Önce mevcut bileşeni ve onun kullandığı veri modellerini takip et. `app/src/views.rs` gibi büyük dosyaları baştan yazma; çalışan sayfaları taklit eden sahte arayüz koyma.
3. Yeni bağımlılık ekleme. Gerçek ihtiyaç varsa nedenini, paket etkisini ve alternatifini açıkla.
4. Var olan tema, klavye kısayolları, Türkçe metinler ve erişilebilir etiketlerle tutarlı kal.
5. Kalıcı veri biçimini değiştirmek gerekiyorsa yedekleme ve eski sürümden geçiş yolunu ekle. Başarısız geçişte kullanıcının verisini silme.
6. Ekran görüntülerini gerçek çalışan uygulamadan al. Eski 1.8.0 veya 1.13.1 görsellerini yeni sürüm gibi kullanma; README’deki göreli yolların gerçekten bulunan dosyalara işaret ettiğini kontrol et.

## Sürüm ve yayın dosyaları

- Uygulama sürümünü yalnızca istenen sürüm gerçekten hazır olduğunda `app/Cargo.toml` ve ilgili paketleme adımlarında güncelle. v1.17.0 hedefleniyorsa changelog başlığı ve paket adı bu sürümle tutarlı olsun.
- Firmware sürümü ayrı yönetilir. `dagitim/firmware.json`, `.uf2` dosyasının adı ve içerdiği firmware sürümü birlikte doğrulanmadan değiştirilmesin.
- Yeni kullanıcıya görünen değişiklikleri `DEGISIKLIK.txt`, uygun `BENI-OKU-<sürüm>.txt` dosyası ve README’de aynı bilgilerle anlat. Yapılmamış özellik yazma; kullanıcıdan gereken manuel firmware adımını açıkça belirt.
- `VIBE_CODE_SURUM_KURALLARI.md` dosyasındaki yayın düzenini uygula: `yukle.ps1` GitHub kökünü `kaynak/` klasöründeki dosyalardan yeniden kurar. Kalıcı README ve görseller `kaynak/README.md` ile `kaynak/assets/` içinde de bulunmalı. Yalnızca GitHub kökündeki README’yi değiştirip bırakma.
- `yukle.ps1` içindeki eksik README/görsel korumasını kaldırma ve `.git` dışındaki GitHub dosyalarını silen akışı gevşetme.
- `.github/workflows/release.yml` sürüm etiketiyle paket üretiyor. Etiket veya yayın oluşturmadan önce uygulama, firmware, notlar, kurulum dosyaları ve varlıkların aynı sürüme ait olduğunu doğrula. Kullanıcı açıkça istemedikçe yayın yayımlama veya donanıma firmware basma.

## Doğrulama ve teslim

Değişiklikten sonra en azından uygun olanları çalıştır ve gerçek sonucu bildir:

- `cargo fmt --check`
- Uygulama için `cd app` ardından `cargo build --release --locked`
- Firmware değiştiyse `cd firmware` ardından proje talimatlarına göre hedefli derleme
- İlgili mevcut testler; donanım gerektiren kontroller için kullanıcıya gereken adımı yaz
- `git diff --check`, `git status` ve değişen dosyaların incelenmesi

Derleme veya test çalıştırılamıyorsa başarılıymış gibi yazma; eksik önkoşulu ve doğrulanmayan alanı belirt. Teslim notunda şunları ver:

- Ne değişti ve hangi dosyalarda
- Korunan kullanıcı verisi/protokol davranışı
- Çalıştırılan doğrulama komutları ve sonuçları
- Firmware veya kullanıcı kurulumu için gereken adımlar
- Yayınlanmadıysa bunun durumu

Önce kısa bir uygulama planı çıkar, sonra işi yap. İstenen kapsam dışındaki yeniden yazımları, firmware değişikliklerini ve depodaki ilgisiz düzeltmeleri ekleme.
