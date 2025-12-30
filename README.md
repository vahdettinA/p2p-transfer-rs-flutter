Temel Özellikler

🚀 Gerçek P2P Transfer (Serverless)

🔐 Güvenli Bağlantı (şifreleme & handshake altyapısı)

📦 Chunk tabanlı dosya aktarımı

🔁 Kesintiye dayanıklı transfer (resume edilebilir yapı)

📱 Flutter ile cross platform desteği

⚙️ Rust ile yüksek performans & düşük bellek kullanımı

🌐 LAN & WAN desteği (NAT traversal opsiyonel)

Mimari Genel Bakış
Flutter UI
   ↓
Platform Channel / FFI
   ↓
Rust Core (P2P Engine)
   ├── Peer Discovery
   ├── Connection Manager
   ├── Encryption Layer
   ├── Chunk Scheduler
   └── File Stream Handler
Neden Rust?

Memory‑safe

Yüksek performans

Network ve concurrency için ideal

Neden Flutter?

Tek kod tabanı

Hızlı UI geliştirme

Mobil + desktop potansiyeli
