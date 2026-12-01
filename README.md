# 🌍 Dünya Hava Durumu

Rust ile yazılmış, terminalde çalışan bir hava durumu uygulaması. Dünyadaki herhangi bir şehrin anlık hava durumunu ve 7 günlük tahminini gösterir.

Veriler [Open-Meteo](https://open-meteo.com/) üzerinden alınır. Ücretsizdir ve **API anahtarı gerekmez**.

## Örnek Çıktı

```
══════════════════════════════════════════════════════
 📍 Ankara, Türkiye Cumhuriyeti
    39.92°, 32.85°  |  Saat dilimi: Europe/Istanbul
    Yerel saat: 2026-12-01 18:30
══════════════════════════════════════════════════════
 🌨️  Hafif kar
 🌡️  Sıcaklık     : 0.5°C (hissedilen -2.0°C)
 💧 Nem          : %90
 💨 Rüzgar       : 1.8 km/s KD (37°)
 🔽 Basınç       : 1024 hPa
 🌅 Gün doğumu   : 07:50   🌇 Gün batımı: 17:24

 7 Günlük Tahmin
 ──────────────────────────────────────────────────────
 Salı 01.12       🌨️    3.2° /   0.1°  ☔  %55  Hafif kar
 Çarşamba 02.12   🌨️    3.8° /  -0.2°  ☔  %45  Hafif kar
 Perşembe 03.12   ☁️    6.6° /   2.2°  ☔  %33  Kapalı
 ...
```

## Özellikler

- 🔎 Dünyadaki herhangi bir şehri arama (aynı isimde birden fazla yer çıkarsa listeden seçme)
- 🌡️ Anlık sıcaklık ve hissedilen sıcaklık
- 💧 Nem, 💨 rüzgar hızı ve yönü, 🔽 hava basıncı
- 🌅 Gün doğumu ve gün batımı saatleri
- 📅 7 günlük tahmin: en yüksek/en düşük sıcaklık ve yağış ihtimali
- 🇹🇷 Türkçe arayüz, emojili hava durumu açıklamaları
- 📝 Her satırı Türkçe olarak açıklanmış kaynak kod (öğrenmek isteyenler için)

## Kurulum

Bilgisayarınızda [Rust](https://www.rust-lang.org/tr/tools/install) kurulu olmalıdır.

```bash
git clone https://github.com/<kullanici-adiniz>/dunya-hava-durumu.git
cd dunya-hava-durumu
cargo build --release
```

## Kullanım

**Etkileşimli mod** (şehir adı sorar, çıkmak için `q` yazın):

```bash
cargo run
```

**Tek seferlik sorgu:**

```bash
cargo run -- İstanbul
cargo run -- New York
cargo run -- Tokyo
```

## Kullanılan Kütüphaneler

| Kütüphane | Ne işe yarar |
|-----------|--------------|
| [reqwest](https://crates.io/crates/reqwest) | HTTP istekleri göndermek |
| [serde](https://crates.io/crates/serde) | JSON verisini Rust yapılarına dönüştürmek |

## Lisans

Bu proje [MIT Lisansı](LICENSE) ile lisanslanmıştır.
