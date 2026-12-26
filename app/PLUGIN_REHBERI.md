# Nexapad Studio – Plugin Rehberi (v0.7)

Plugin eklemek için **derleme gerekmez**. Bir klasör oluştur, uygulamada **Diğer > Pluginler > Yeniden yükle**'ye bas.

## 1) Nereye konur?
`%APPDATA%\NexapadStudio\plugins\<plugin_adi>\` (Pluginler sekmesindeki **Klasörü aç** butonu açar).
```
plugin.toml     # kimlik, eylemler, ayarlar
main.lua        # kod (Lua 5.4)
```

## 2) plugin.toml
```toml
name = "WLED"
description = "Masa lambasi"
main = "main.lua"                  # istege bagli

# --- ISIMLI EYLEMLER (onerilen) ---
[[actions]]
id = "toggle"
name = "WLED Aç/Kapat"      # tam ad (üstüne gelince görünür)
short = "Aç/Kapa"           # tuş kapağındaki kısa yazı (isteğe bağlı)

[[actions]]
id = "next_preset"
name = "WLED Sonraki Preset"
short = "Preset +"

[[actions]]
id = "prev_preset"
name = "WLED Önceki Preset"
short = "Preset -"

# --- KULLANICI AYARLARI (Pluginler sekmesinde form olarak cikar) ---
[[settings]]
key = "host"
label = "WLED adresi (IP veya host adı)"
type = "string"                    # string | number | bool
default = "192.168.1.50"

[[settings]]
key = "timeout"
label = "Zaman aşımı (sn)"
type = "number"
default = 3

# --- ESKI YONTEM (hala calisir) ---
# hotkeys = ["F13", "F14"]
```

### Plugin'in kendi "User" tuşları
`[[actions]]` ile tanımladığın her eylem, **Tuşlar sekmesi > User** kategorisinde plugin adının altında kendi tuşu olarak görünür (Nexapad'in kendi OLED tuşunun yanında). Kullanıcı pad tuşunu seçer, User kategorisinden "Aç/Kapa" gibi plugin tuşuna tıklar; pad tuşunun kapağında da o yazı görünür. F tuşu görmez/yazmaz. Uygulama arka planda her eyleme sabit bir Ctrl/Shift/Alt + F13…F24 kombinasyonu atar (84 kadar eylem, `%APPDATA%\NexapadStudio\action_slots.toml` içinde saklanır). Plugin kodunda sadece `on_action(id)` yazılır.

### Kısayol hataları
- Her plugin'in dinlediği kısayollar Pluginler sekmesinde listelenir (yeşil = tamam, kırmızı = hata).
- Bir kısayol başka plugin'le çakışırsa hata çakışan plugin'in adını söyler. Başka uygulama tutuyorsa ayrıca belirtilir.
- Bir kısayol başarısız olursa diğerleri etkilenmez.
- "Yeniden yükle" önce tüm kısayolları serbest bırakır, sonra yeniden kaydeder.
- Uygulamanın ikinci kopyası açılmaz (mevcut pencere öne gelir). Böylece iki kopya aynı tuşları tutup "already registered" hatası vermez.

## 3) main.lua – olaylar
```lua
function on_action(id)   -- plugin.toml'daki [[actions]] id'si
end
function on_key(key)     -- (eski) hotkeys = ["F13"] ile; key = "F13"
end
function on_tick()       -- (istege bagli) saniyede bir
end
```
- Her plugin **kendi iş parçacığında** çalışır. Olaylar **kuyruğa girer, kaybolmaz**; aynı plugin'de sırayla işlenir (bir `on_action` uzun sürerse sonrakiler bekler).
- Her olay için Kayıt sekmesine süre yazılır: `[WLED] on_action toggle: 120 ms (kuyrukta 0 ms)`.
- Hata olursa Pluginler sekmesinde kırmızı yazar.

## 4) nexapad API
| Fonksiyon | Ne yapar |
|---|---|
| `nexapad.log(metin)` | Kayıt sekmesine yazar |
| `nexapad.setting(anahtar)` | `[[settings]]` değeri (string/number/bool). Kullanıcı formdan değiştirince **yeniden başlatmadan** yeni değer okunur |
| `nexapad.http(metod, url, basliklar, govde, secenekler)` → `durum, govde` | HTTP. `secenekler = {timeout = 3, log = true, keepalive = false}`. Varsayılan zaman aşımı 5 sn. Ağ hatasında **hata fırlatır** (`pcall` ile sar). Her istek **yeni bağlantı** açar (WLED/ESP cihazlar boşta kalan bağlantıyı sessizce kapattığı için eski bağlantıyı kullanan ilk istek takılırdı); sadece çok sık istek için `keepalive = true`. DNS sonucu önbellekte tutulur: süre dolunca eski adres hemen kullanılır, yenisi arka planda çözülür (ilk tuş basışı beklemez). Bağlantı hiç kurulamazsa bir kez otomatik yeniden denenir |
| `nexapad.resolve(host)` → `"192.168.1.50"` veya `nil` | Ad çözümü (önbellekli) |
| `nexapad.udp_send(host, port, veri)` | UDP paketi |
| `nexapad.mqtt_connect{host=, port=1883, username=, password=, client_id=}` | MQTT'ye bağlanır; bağlantı açık tutulur, kopunca kendiliğinden yeniden bağlanır (Kayıt'a yazar) |
| `nexapad.mqtt_publish(topic, veri, {retain=false, qos=0})` | Yayınlar |
| `nexapad.mqtt_subscribe(topic, function(topic, veri) ... end)` | Abone olur (`+` ve `#` joker desteklenir) |
| `nexapad.json_decode(metin)` / `nexapad.json_encode(tablo)` | JSON |
| `nexapad.exec(program, {arglar})` → `kod, stdout, stderr` | Harici program (pencere açmaz) |
| `nexapad.sleep(ms)` | Bekler (bu plugin'in iş parçacığında) |
| `nexapad.send_keys(kisayol, ...)` | Klavye tuşu basar (Windows). Her argüman bir kısayol: `"alt+shift+z"`, `"ctrl+f13"`, `"media_stop"`. Tuş adları: a-z, 0-9, f1-f24, enter, esc, tab, space, backspace, delete, insert, home, end, pageup, pagedown, left/right/up/down; modifier: ctrl, shift, alt, win; medya: media_play, media_stop, media_next, media_prev, volume_up, volume_down, volume_mute. Kısayollar sırayla gönderilir |
| `nexapad.open_url(url)` | Tarayıcıda açar |
| `nexapad.listen_once(port, sn)` → `"/callback?code=..."` veya `nil` | OAuth yönlendirmesi için tek istek bekler |
| `nexapad.storage_get(k)` / `nexapad.storage_set(k, v)` | Kalıcı küçük metin (token, sayaç) |
| `nexapad.base64_encode(m)`, `nexapad.url_encode(m)` | Yardımcılar |
| `require("dosya")` | Aynı klasördeki `dosya.lua` |

Ağ hatası mesajı nerede gecikme olduğunu söyler: "DNS çözümü başarısız", "bağlantı kurulamadı", "cevap gelmedi / zaman aşımı". Pluginler sekmesindeki **Ayrıntılı süre logları** kutusu açıksa her `nexapad.http` çağrısı `-> 200: 85 ms (DNS 0 ms)` şeklinde loglanır.

Standart Lua kütüphaneleri (`string`, `table`, `os`, `io`, `math`) açık. Sadece güvendiğin plugin'leri kur.

## 5) Henüz OLMAYANLAR
- Ağdaki cihazları mDNS ile bulma (`discover_mdns`). Şimdilik IP/host adı ayarlardan girilir.
- `tcp_*` soket yardımcıları.
- Uygulama başına ses/mute (Windows Core Audio), OLED'e yazı.

## 6) Tam örnek: WLED
`plugin.toml` yukarıdaki gibi ([[actions]] toggle / next_preset / prev_preset, [[settings]] host, timeout, max_preset).
```lua
local function post(body)
  local host = nexapad.setting("host")
  local ok, status = pcall(nexapad.http, "POST", "http://" .. host .. "/json/state",
    { ["Content-Type"] = "application/json" }, body, { timeout = nexapad.setting("timeout") })
  if not ok then nexapad.log("WLED hata: " .. tostring(status)) end
end

local function preset(delta)
  local max = nexapad.setting("max_preset") or 10
  local n = tonumber(nexapad.storage_get("ps") or "1")
  n = ((n - 1 + delta) % max) + 1
  nexapad.storage_set("ps", tostring(n))
  post('{"ps":' .. n .. '}')
end

function on_action(id)
  if id == "toggle" then post('{"on":"t"}')
  elseif id == "next_preset" then preset(1)
  elseif id == "prev_preset" then preset(-1) end
end
```

## 7) Vibe coding için hazır prompt (kopyala–yapıştır)

````
Sen Nexapad Studio için Lua plugin yazan bir asistansın. Çıktın: plugin.toml ve main.lua (gerekirse ek .lua dosyaları). Kodun sonunda kurulum/test adımlarını kısaca yaz.

KURALLAR
- Lua 5.4. Her plugin kendi iş parçacığında çalışır; olaylar sırayla kuyruğa girer. on_action uzun sürmesin.
- plugin.toml:
    name (zorunlu), description, main.
    [[actions]] id="...", name="Tam ad", short="Tuş kapağında kısa yazı (en fazla ~8 karakter)"   -> Tuşlar > User kategorisinde plugin'in kendi tuşu olur (F tuşu YAZMA). İstenen her tuş için ayrı [[actions]] yaz.
    [[settings]] key, label, type ("string"|"number"|"bool"), default   -> kullanıcı formdan düzenler.
    (eski yöntem: hotkeys=["F13"] + on_key(key); yeni plugin'lerde actions kullan.)
- main.lua global fonksiyonları: on_action(id), (isteğe bağlı) on_tick() saniyede bir, (eski) on_key(key).
- Kullanıcıya ait değerleri (adres, port, token, kullanıcı adı...) kodun içine gömme; [[settings]] tanımla ve nexapad.setting("key") ile oku.
- Hazır API (global `nexapad`):
  nexapad.log(metin)
  nexapad.setting(anahtar) -> string|number|bool|nil
  nexapad.http(metod, url, basliklar_veya_nil, govde_veya_nil, {timeout=sn, log=true}) -> durum_kodu, govde   (ağ hatasında hata fırlatır: pcall kullan; varsayılan zaman aşımı 5 sn; DNS önbellekli)
  nexapad.resolve(host) -> ip|nil
  nexapad.udp_send(host, port, veri)
  nexapad.mqtt_connect{host=,port=,username=,password=,client_id=} ; nexapad.mqtt_publish(topic, veri, {retain=false,qos=0}) ; nexapad.mqtt_subscribe(topic, function(topic, veri) end)
  nexapad.json_decode(metin) / nexapad.json_encode(tablo)
  nexapad.exec(program, {arglar}) -> kod, stdout, stderr
  nexapad.sleep(ms) ; nexapad.open_url(url)
  nexapad.send_keys("alt+shift+z", "media_stop", ...)   (Windows'ta klavye tuşu basar; ctrl/shift/alt/win + a-z, 0-9, f1-f24, enter, esc, tab, space, ok tuşları, media_play/media_stop/media_next/media_prev/volume_up/volume_down/volume_mute)
  nexapad.listen_once(port, sn) -> "/yol?sorgu"|nil   (OAuth yönlendirmesi, 127.0.0.1)
  nexapad.storage_get(k) / nexapad.storage_set(k, v)   (kalıcı metin: token, sayaç)
  nexapad.base64_encode(m) / nexapad.url_encode(m) ; require("dosya")
- Başka kütüphane YOK (LuaSocket, cjson yok).
- Hataları pcall ile yakala, nexapad.log ile yaz; plugin çökmesin.
- Yavaşlık olmasın: aynı ağ cihazına sık istek atıyorsan nexapad.http'yi kullan (bağlantı yeniden kullanılır), host adı yerine ayarlardan gelen IP'yi tercih et.

İSTEĞİM:
<buraya ne istediğini yaz>
````
