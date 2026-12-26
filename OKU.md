# Nexapad RMK
1. BOOTSEL basılıyken USB tak, nexapad-rmk.uf2 dosyasını RPI-RP2 sürücüsüne kopyala.
2. nexapad-rmk.exe çalıştır (yanındaki plugins klasörüyle birlikte).
Ayarlar ve pluginler: %APPDATA%\NexapadRMK. Yedek: %USERPROFILE%\nexapad-rmk-yedek.json
Derleme: ./setup.sh (RMK'yi indirir), sonra app/ veya firmware/ içinde cargo build --release
