# Nexapad RMK
1. BOOTSEL basılıyken USB tak, nexapad-4x5-firmware-1.6.0.uf2 (NexaPad 4x5) veya nexapad-3x6-firmware-1.0.2.uf2 (NexaPad 3x6) dosyasını RPI-RP2 sürücüsüne kopyala.
2. nexapad-rmk.exe çalıştır (yanındaki plugins klasörüyle birlikte).
Ayarlar ve pluginler: %APPDATA%\NexapadRMK. Yedek: %USERPROFILE%\nexapad-rmk-yedek.json
Derleme: ./setup.sh (RMK'yi indirir), sonra app/ veya firmware-4x5/ (NexaPad 4x5), firmware-3x6/ (NexaPad 3x6) içinde cargo build --release
