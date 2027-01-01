# Vibe Code için Nexapad RMK sürüm ve README kuralları

Bu projede her yeni sürümü hazırlarken aşağıdaki kuralları uygula. Önce mevcut dosyaları ve sürüm değişikliklerini oku; sonra kodu, paketlemeyi ve GitHub sayfasını birlikte güncelle.

## En önemli kural: README kaybolmasın

Yayınlama betiği `yukle.ps1` içindeki `Surum-Kaydet` işlevi, GitHub deposundaki `.git` dışındaki dosyaları siler ve ardından `$kaynak` klasörünün içeriğini depo köküne kopyalar. Bu nedenle GitHub kökündeki `README.md` tek başına kalıcı kaynak değildir.

- README’nin tek doğru kaynağı `kaynak/README.md` olsun.
- Kapak ve ekran görüntüsü dosyaları `kaynak/assets/` içinde bulunsun.
- Yayınlamadan sonra GitHub kökünde `README.md`, README’de kullanılan tüm `assets/` görsellerinin bulunduğunu doğrula.
- `kaynak/README.md` veya gerekli görseller eksikse yayınlama. `yukle.ps1` içindeki koruma kontrolünü kaldırma.
- README’yi sade bir şablonla değiştirme, görsel bağlantılarını silme ve README değişikliklerini sadece depo köküne yazıp bırakma.

## Her sürümde yapılacaklar

1. `kaynak/app/Cargo.toml` içindeki sürüm numarasını oku; `kaynak/DEGISIKLIK.txt`, dağıtım notları ve README’de aynı sürümü kullan.
2. `kaynak/README.md` içindeki **Sürüm hakkında** bölümünü yeni sürüme göre güncelle. En yeni sürüm en üstte bulunsun. Yalnızca gerçekten yapılan değişiklikleri kısa ve kullanıcı dilinde yaz.
3. Firmware sürümü değiştiyse README’de ve `kaynak/dagitim/BENI-OKU-<uygulama sürümü>.txt` dosyasında belirt. Uygulama içi güncellemenin firmware’i güncelleyip güncellemediğini açıkça yaz.
4. Kapak ile ekran görüntüsü bağlantılarını koru. Görsel değişirse yeni dosyayı `kaynak/assets/` içine koy ve README bağlantısını güncelle.
5. Sürüm notlarında yeni özellikleri, düzeltmeleri ve kullanıcıdan istenen manuel adımları belirt. Değişmeyen özellikleri değişiklik gibi yazma.
6. Yeni sürüm paketini hazırladıktan sonra `yukle.ps1` kontrolünün eksik README veya görsel varsa işlemi durdurduğunu doğrula.
7. Yayınlamadan önce GitHub’a gidecek `kaynak/README.md` dosyasını açıp incele; sayfa metni, sürüm notları ve göreli görsel yolları yerinde olmalı.

## README sürüm notu biçimi

```md
## Sürüm hakkında

### v1.8.2

- Bu sürümde kullanıcıya görünen değişiklik.
- Düzeltme veya gerekli manuel kurulum adımı.
```

Gerçek değişiklik yoksa madde uydurma. Firmware değişmediyse bunu ancak kullanıcı için yararlı olduğunda açıkça belirt.

## Yayın öncesi kontrol listesi

- [ ] `kaynak/README.md` yeni sürümün gerçek değişikliklerini anlatıyor.
- [ ] README’de kullanılan tüm `kaynak/assets/` görselleri pakette var.
- [ ] README’deki göreli görsel yolları, kaynak `kaynak/` içeriği depo köküne kopyalandığında doğru çalışıyor.
- [ ] `yukle.ps1` eksik README veya görsel bulunduğunda GitHub dosyalarını silmeden önce hata veriyor.
- [ ] Firmware `.uf2`, kurulum notu, uygulama sürümü ve değişiklik günlüğü birbiriyle tutarlı.
- [ ] Son GitHub README’si yeni sürüm commit’inden sonra tekrar kontrol edildi.

README ve görseller de sürüm paketinin kaynak dosyalarıdır. Yeni sürüm hazırlarken bunları `kaynak/` içine eklemeden yayınlama.

## Cihaz modeli adlandırma kuralı

- Bir cihaza özel olan her yeni dosya ve klasörün adında model numarası bulunur (`4x5`, `3x6` gibi). Örnek: `nexapad-3x6-firmware-1.0.0.uf2`, `firmware-3x6/`.
- Yeni bir model eklenirken firmware, UF2, kasa/3D model ve notlar aynı şekilde adlandırılır; her modele ayrı bir USB ürün kimliği (PID) verilir.
- Ana ZIP'in en üst klasöründe her modelin UF2 dosyası, model numarasıyla adlandırılmış olarak bulunur.
- Bütün modellerin ortak kullandığı dosyalara model numarası eklenmez.
- Bir dosyanın adı değişirse onu kullanan yerler de güncellenir (`firmware.json`, `.iss`, `BENI-OKU`, `README`).
