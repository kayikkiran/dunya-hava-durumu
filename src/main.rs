//! Dünya Hava Durumu - Open-Meteo API (API anahtarı gerektirmez)
//!
//! Kullanım:
//!   cargo run                -> etkileşimli mod
//!   cargo run -- İstanbul    -> tek şehir sorgusu

use reqwest::blocking::Client; // HTTP istekleri atmak için senkron (bekleyen) istemciyi içe aktarır
use serde::Deserialize; // JSON'u struct'a çevirmeyi sağlayan özelliği (trait) içe aktarır
use std::error::Error; // Genel hata türü (trait) - farklı hataları tek tipte toplamak için
use std::io::{self, Write}; // Klavyeden okuma (stdin) ve ekrana yazma (stdout, flush) için

type Sonuc<T> = Result<T, Box<dyn Error>>; // Kısaltma: "ya T değeri ya da herhangi bir hata" döndüren tür

// ---------- Geocoding (şehir -> koordinat) ----------

#[derive(Deserialize)] // Bu struct'ın JSON'dan otomatik doldurulmasını sağlar
struct GeoYanit { // Şehir arama API'sinin cevabını temsil eder
    results: Option<Vec<Konum>>, // Bulunan konumların listesi; hiç sonuç yoksa API bu alanı göndermez (None)
} // GeoYanit sonu

#[derive(Deserialize, Clone)] // JSON'dan okunabilir + kopyalanabilir (clone) yapar
struct Konum { // Tek bir şehir/konum bilgisi
    name: String, // Şehrin adı (ör. "Ankara")
    latitude: f64, // Enlem (kuzey-güney konumu)
    longitude: f64, // Boylam (doğu-batı konumu)
    country: Option<String>, // Ülke adı (bazen olmayabilir, o yüzden Option)
    admin1: Option<String>, // İl/eyalet gibi bölge adı (olmayabilir)
} // Konum sonu

// ---------- Hava durumu ----------

#[derive(Deserialize)] // JSON'dan otomatik doldurulur
struct HavaYanit { // Hava durumu API'sinin cevabının tamamı
    timezone: String, // Konumun saat dilimi (ör. "Europe/Istanbul")
    current: Anlik, // Şu anki hava durumu
    daily: Gunluk, // Günlük tahminler
} // HavaYanit sonu

#[derive(Deserialize)] // JSON'dan otomatik doldurulur
struct Anlik { // Anlık hava verileri
    time: String, // Ölçüm zamanı (ör. "2026-12-01T18:30")
    temperature_2m: f64, // Yerden 2 metre yükseklikteki sıcaklık (°C)
    apparent_temperature: f64, // Hissedilen sıcaklık (°C)
    relative_humidity_2m: f64, // Bağıl nem (%)
    weather_code: u8, // WMO hava durumu kodu (0 = açık, 61 = yağmur, vb.)
    wind_speed_10m: f64, // 10 metredeki rüzgar hızı (km/s)
    wind_direction_10m: f64, // Rüzgar yönü (derece, 0 = kuzey)
    pressure_msl: f64, // Deniz seviyesine göre hava basıncı (hPa)
    is_day: u8, // 1 = gündüz, 0 = gece
} // Anlik sonu

#[derive(Deserialize)] // JSON'dan otomatik doldurulur
struct Gunluk { // Günlük tahminler; her alan bir liste, aynı indeks aynı güne denk gelir
    time: Vec<String>, // Tarihler (ör. "2026-12-01")
    weather_code: Vec<u8>, // Her günün hava durumu kodu
    temperature_2m_max: Vec<f64>, // Her günün en yüksek sıcaklığı
    temperature_2m_min: Vec<f64>, // Her günün en düşük sıcaklığı
    precipitation_probability_max: Vec<Option<f64>>, // Yağış ihtimali (%); bazı günlerde boş (null) gelebilir
    sunrise: Vec<String>, // Gün doğumu zamanları
    sunset: Vec<String>, // Gün batımı zamanları
} // Gunluk sonu

fn sehir_ara(client: &Client, ad: &str) -> Sonuc<Vec<Konum>> { // Şehir adını alır, eşleşen konumların listesini döndürür
    let yanit: GeoYanit = client // HTTP istemcisini kullanarak...
        .get("https://geocoding-api.open-meteo.com/v1/search") // ...şehir arama adresine GET isteği hazırlar
        .query(&[("name", ad), ("count", "5"), ("language", "tr"), ("format", "json")]) // URL parametreleri: aranan ad, en fazla 5 sonuç, Türkçe isimler, JSON formatı
        .send()? // İsteği gönderir; ağ hatası olursa (?) hatayı yukarı iletir
        .error_for_status()? // Sunucu 4xx/5xx hata kodu döndürdüyse bunu hataya çevirir
        .json()?; // Cevabı JSON olarak okuyup GeoYanit struct'ına dönüştürür
    Ok(yanit.results.unwrap_or_default()) // Sonuç listesini döndürür; sonuç yoksa boş liste döndürür
} // sehir_ara sonu

fn hava_getir(client: &Client, k: &Konum) -> Sonuc<HavaYanit> { // Verilen konumun hava durumunu API'den çeker
    let yanit = client // HTTP istemcisini kullanarak...
        .get("https://api.open-meteo.com/v1/forecast") // ...hava tahmini adresine GET isteği hazırlar
        .query(&[ // URL parametreleri listesi başlar
            ("latitude", k.latitude.to_string()), // Enlem parametresi (sayıyı metne çevirir)
            ("longitude", k.longitude.to_string()), // Boylam parametresi
            ( // "current" parametresi başlar
                "current", // Anlık olarak istenen veriler:
                "temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,\
                 wind_speed_10m,wind_direction_10m,pressure_msl,is_day" // sıcaklık, hissedilen, nem, kod, rüzgar, yön, basınç, gündüz mü
                    .to_string(), // Metni String türüne çevirir
            ), // "current" parametresi biter
            ( // "daily" parametresi başlar
                "daily", // Günlük olarak istenen veriler:
                "weather_code,temperature_2m_max,temperature_2m_min,\
                 precipitation_probability_max,sunrise,sunset" // kod, max/min sıcaklık, yağış ihtimali, gün doğumu/batımı
                    .to_string(), // Metni String türüne çevirir
            ), // "daily" parametresi biter
            ("timezone", "auto".to_string()), // Saatleri konumun kendi saat diliminde ver
            ("forecast_days", "7".to_string()), // 7 günlük tahmin iste
        ]) // Parametre listesi biter
        .send()? // İsteği gönderir; hata olursa yukarı iletir
        .error_for_status()? // Sunucu hata kodu döndürdüyse hataya çevirir
        .json()?; // Cevabı HavaYanit struct'ına dönüştürür
    Ok(yanit) // Hava durumu verisini başarıyla döndürür
} // hava_getir sonu

/// WMO hava durumu kodlarını Türkçe açıklama + emojiye çevirir.
fn hava_aciklama(kod: u8, gunduz: bool) -> (&'static str, &'static str) { // (açıklama, emoji) ikilisi döndürür
    match kod { // Koda göre hangi durumda olduğumuza bakar
        0 => ("Açık", if gunduz { "☀️" } else { "🌙" }), // 0: açık hava; gündüzse güneş, geceyse ay
        1 => ("Çoğunlukla açık", if gunduz { "🌤️" } else { "🌙" }), // 1: çoğunlukla açık
        2 => ("Parçalı bulutlu", "⛅"), // 2: parçalı bulutlu
        3 => ("Kapalı", "☁️"), // 3: kapalı
        45 | 48 => ("Sisli", "🌫️"), // 45 veya 48: sis
        51 | 53 | 55 => ("Çisenti", "🌦️"), // 51/53/55: çisenti (hafif-orta-yoğun)
        56 | 57 => ("Dondurucu çisenti", "🌧️"), // 56/57: donan çisenti
        61 => ("Hafif yağmur", "🌦️"), // 61: hafif yağmur
        63 => ("Yağmur", "🌧️"), // 63: orta yağmur
        65 => ("Şiddetli yağmur", "🌧️"), // 65: şiddetli yağmur
        66 | 67 => ("Dondurucu yağmur", "🌧️"), // 66/67: donan yağmur
        71 => ("Hafif kar", "🌨️"), // 71: hafif kar
        73 => ("Kar", "❄️"), // 73: orta kar
        75 => ("Yoğun kar", "❄️"), // 75: yoğun kar
        77 => ("Kar taneleri", "🌨️"), // 77: kar taneleri
        80..=82 => ("Sağanak yağış", "🌧️"), // 80'den 82'ye kadar: sağanak yağmur
        85 | 86 => ("Kar sağanağı", "🌨️"), // 85/86: kar sağanağı
        95 => ("Gök gürültülü fırtına", "⛈️"), // 95: fırtına
        96 | 99 => ("Dolulu fırtına", "⛈️"), // 96/99: dolulu fırtına
        _ => ("Bilinmiyor", "❔"), // Diğer tüm kodlar: bilinmiyor
    } // match sonu
} // hava_aciklama sonu

fn ruzgar_yonu(derece: f64) -> &'static str { // Rüzgar derecesini yön kısaltmasına çevirir (ör. 90° -> "D")
    const YONLER: [&str; 8] = ["K", "KD", "D", "GD", "G", "GB", "B", "KB"]; // 8 ana yön: Kuzey, Kuzeydoğu, Doğu, ...
    YONLER[(((derece % 360.0) + 22.5) / 45.0) as usize % 8] // Her yön 45° kaplar; 22.5 ekleyip 45'e bölerek en yakın yönün sırasını bulur
} // ruzgar_yonu sonu

fn gun_adi(tarih: &str) -> String { // "YYYY-MM-DD" tarihinden "Pazartesi 07.12" gibi bir metin üretir
    // "YYYY-MM-DD" -> haftanın günü (Zeller/Sakamoto algoritması)
    let p: Vec<i32> = tarih.split('-').filter_map(|s| s.parse().ok()).collect(); // Tarihi '-' ile böler, parçaları sayıya çevirir: [yıl, ay, gün]
    if p.len() != 3 { // Tarih beklenen formatta değilse...
        return tarih.to_string(); // ...olduğu gibi geri döndürür
    } // if sonu
    let (mut y, m, d) = (p[0], p[1], p[2]); // Yıl (değişebilir), ay ve gün değişkenlerine ayırır
    const T: [i32; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4]; // Sakamoto algoritmasının her ay için sabit tablosu
    if m < 3 { // Ocak ve Şubat ise...
        y -= 1; // ...algoritma gereği bir önceki yıl gibi hesaplanır
    } // if sonu
    let g = (y + y / 4 - y / 100 + y / 400 + T[(m - 1) as usize] + d) % 7; // Haftanın gününü hesaplar (0 = Pazar ... 6 = Cumartesi); artık yılları da hesaba katar
    const GUNLER: [&str; 7] = ["Pazar", "Pazartesi", "Salı", "Çarşamba", "Perşembe", "Cuma", "Cumartesi"]; // Gün isimleri tablosu
    format!("{} {:02}.{:02}", GUNLER[g as usize], d, m) // "Gün GG.AA" biçiminde metin oluşturur (ör. "Salı 01.12")
} // gun_adi sonu

fn saat(zaman: &str) -> &str { // "2026-12-01T07:50" gibi bir metinden sadece saati ("07:50") alır
    zaman.split('T').nth(1).unwrap_or(zaman) // 'T' harfinden böler, ikinci parçayı alır; yoksa metnin tamamını döndürür
} // saat sonu

fn konum_etiketi(k: &Konum) -> String { // Konumu "Şehir, Bölge, Ülke" biçiminde okunabilir metne çevirir
    let mut s = k.name.clone(); // Şehir adıyla başlar
    if let Some(a) = &k.admin1 { // Bölge bilgisi varsa...
        if a != &k.name { // ...ve şehir adıyla aynı değilse (tekrar olmasın diye)...
            s.push_str(&format!(", {a}")); // ...sonuna ", Bölge" ekler
        } // iç if sonu
    } // dış if sonu
    if let Some(c) = &k.country { // Ülke bilgisi varsa...
        s.push_str(&format!(", {c}")); // ...sonuna ", Ülke" ekler
    } // if sonu
    s // Oluşan metni döndürür
} // konum_etiketi sonu

fn goster(k: &Konum, h: &HavaYanit) { // Hava durumunu ekrana güzel bir şekilde yazdırır
    let c = &h.current; // Anlık verilere kısa bir isimle erişmek için
    let (aciklama, ikon) = hava_aciklama(c.weather_code, c.is_day == 1); // Hava koduna göre açıklama ve emojiyi bulur

    println!(); // Boş satır
    println!("══════════════════════════════════════════════════════"); // Üst çerçeve çizgisi
    println!(" 📍 {}", konum_etiketi(k)); // Konum adını yazar
    println!("    {:.2}°, {:.2}°  |  Saat dilimi: {}", k.latitude, k.longitude, h.timezone); // Koordinatları (2 basamak) ve saat dilimini yazar
    println!("    Yerel saat: {}", c.time.replace('T', " ")); // Yerel saati yazar ('T' harfini boşlukla değiştirerek)
    println!("══════════════════════════════════════════════════════"); // Alt çerçeve çizgisi
    println!(" {ikon}  {aciklama}"); // Hava durumu emojisi ve açıklaması
    println!(" 🌡️  Sıcaklık     : {:.1}°C (hissedilen {:.1}°C)", c.temperature_2m, c.apparent_temperature); // Sıcaklık ve hissedilen sıcaklık (1 ondalık)
    println!(" 💧 Nem          : %{:.0}", c.relative_humidity_2m); // Nem oranı (tam sayı)
    println!( // Rüzgar satırı başlar
        " 💨 Rüzgar       : {:.1} km/s {} ({:.0}°)", // Şablon: hız, yön kısaltması, derece
        c.wind_speed_10m, // Rüzgar hızı
        ruzgar_yonu(c.wind_direction_10m), // Yön kısaltması (ör. "KD")
        c.wind_direction_10m // Yön derecesi
    ); // Rüzgar satırı biter
    println!(" 🔽 Basınç       : {:.0} hPa", c.pressure_msl); // Hava basıncı

    let d = &h.daily; // Günlük verilere kısa bir isimle erişmek için
    if let (Some(gd), Some(gb)) = (d.sunrise.first(), d.sunset.first()) { // Bugünün gün doğumu ve batımı varsa...
        println!(" 🌅 Gün doğumu   : {}   🌇 Gün batımı: {}", saat(gd), saat(gb)); // ...sadece saat kısımlarını yazar
    } // if sonu

    println!(); // Boş satır
    println!(" 7 Günlük Tahmin"); // Bölüm başlığı
    println!(" ──────────────────────────────────────────────────────"); // Ayırıcı çizgi
    for i in 0..d.time.len() { // Her gün için döngü (i = günün sırası)
        let (acik, ik) = hava_aciklama(d.weather_code[i], true); // O günün açıklama ve emojisi (gündüz kabul edilir)
        let yagis = d.precipitation_probability_max[i] // O günün yağış ihtimali...
            .map(|p| format!("%{p:.0}")) // ...varsa "%55" biçimine çevirir
            .unwrap_or_else(|| "-".into()); // ...yoksa "-" yazar
        println!( // Günlük satır başlar
            " {:<16} {}  {:>5.1}° / {:>5.1}°  ☔ {:>4}  {}", // Şablon: gün adı (16 karakter sola yaslı), emoji, max/min (sağa yaslı), yağış, açıklama
            gun_adi(&d.time[i]), // Gün adı ve tarih
            ik, // Emoji
            d.temperature_2m_max[i], // En yüksek sıcaklık
            d.temperature_2m_min[i], // En düşük sıcaklık
            yagis, // Yağış ihtimali
            acik // Açıklama
        ); // Günlük satır biter
    } // for döngüsü sonu
    println!(); // Boş satır
} // goster sonu

fn konum_sec(adaylar: &[Konum]) -> Option<Konum> { // Birden fazla sonuç varsa kullanıcıya seçtirir
    if adaylar.len() == 1 { // Tek sonuç varsa...
        return Some(adaylar[0].clone()); // ...sormadan onu döndürür
    } // if sonu
    println!("\nBirden fazla sonuç bulundu:"); // Bilgi mesajı
    for (i, k) in adaylar.iter().enumerate() { // Her adayı sırasıyla dolaşır (i = sıra numarası)
        println!("  {}) {}", i + 1, konum_etiketi(k)); // "1) Paris, Fransa" gibi listeler (1'den başlatır)
    } // for sonu
    let secim = satir_oku("Seçiminiz [1]: ")?; // Kullanıcıdan seçim okur; okunamazsa None döner
    let n: usize = if secim.is_empty() { 1 } else { secim.parse().ok()? }; // Boş bırakılırsa 1 kabul eder; değilse sayıya çevirir (sayı değilse None döner)
    adaylar.get(n.checked_sub(1)?).cloned() // Seçilen sıradaki konumu döndürür; 0 veya listeden büyükse None döner
} // konum_sec sonu

fn satir_oku(istem: &str) -> Option<String> { // Ekrana bir soru yazar ve kullanıcının girdiği satırı döndürür
    print!("{istem}"); // Soruyu yazar (alt satıra geçmeden)
    io::stdout().flush().ok()?; // print! hemen görünmeyebilir; ekrana yazmaya zorlar
    let mut s = String::new(); // Girdiyi tutacak boş metin
    if io::stdin().read_line(&mut s).ok()? == 0 { // Klavyeden bir satır okur; 0 bayt okunduysa giriş bitmiş demektir...
        return None; // EOF - ...bu durumda None döndürür
    } // if sonu
    Some(s.trim().to_string()) // Baştaki/sondaki boşlukları ve satır sonunu temizleyip döndürür
} // satir_oku sonu

fn sorgula(client: &Client, sehir: &str, etkilesimli: bool) -> Sonuc<()> { // Bir şehrin aranması ve hava durumunun gösterilmesi işinin tamamı
    let adaylar = sehir_ara(client, sehir)?; // Şehri arar; hata olursa yukarı iletir
    if adaylar.is_empty() { // Hiç sonuç yoksa...
        println!("❌ \"{sehir}\" bulunamadı."); // ...kullanıcıya bildirir
        return Ok(()); // ...ve fonksiyondan (hatasız) çıkar
    } // if sonu
    let konum = if etkilesimli { // Etkileşimli moddaysak...
        match konum_sec(&adaylar) { // ...kullanıcıya seçtirir
            Some(k) => k, // Geçerli seçim yapıldıysa onu kullanır
            None => { // Geçersiz seçim yapıldıysa...
                println!("Geçersiz seçim."); // ...uyarı verir
                return Ok(()); // ...ve çıkar
            } // None kolu sonu
        } // match sonu
    } else { // Komut satırından tek sorgu ise...
        adaylar[0].clone() // ...sormadan ilk (en olası) sonucu alır
    }; // konum belirlendi
    let hava = hava_getir(client, &konum)?; // Seçilen konumun hava durumunu çeker
    goster(&konum, &hava); // Ekrana yazdırır
    Ok(()) // Başarıyla tamamlandı
} // sorgula sonu

fn main() { // Programın başladığı yer
    let client = Client::builder() // HTTP istemcisi oluşturmaya başlar
        .user_agent("dunya-hava-durumu/0.1") // Sunucuya kendimizi bu isimle tanıtırız
        .timeout(std::time::Duration::from_secs(15)) // Cevap 15 saniyede gelmezse vazgeçer
        .build() // İstemciyi oluşturur
        .expect("HTTP istemcisi oluşturulamadı"); // Oluşturulamazsa bu mesajla programı durdurur

    let args: Vec<String> = std::env::args().skip(1).collect(); // Komut satırı argümanlarını alır (ilki programın adı olduğu için atlanır)
    if !args.is_empty() { // Argüman verildiyse (ör. cargo run -- Paris)...
        if let Err(e) = sorgula(&client, &args.join(" "), false) { // ...argümanları birleştirip ("New York" gibi) tek sorgu yapar
            eprintln!("Hata: {e}"); // Hata olursa hata akışına yazar
            std::process::exit(1); // Hata koduyla (1) programdan çıkar
        } // if sonu
        return; // Tek sorgu bitti, programı sonlandırır
    } // if sonu

    println!("🌍 Dünya Hava Durumu (veri: open-meteo.com)"); // Karşılama mesajı
    println!("Çıkmak için 'q' yazın."); // Kullanım bilgisi
    loop { // Sonsuz döngü: kullanıcı çıkana kadar şehir sorar
        let Some(sehir) = satir_oku("\nŞehir adı: ") else { break }; // Şehir adını okur; giriş kapandıysa (EOF) döngüden çıkar
        if sehir.is_empty() { // Boş satır girildiyse...
            continue; // ...tekrar sorar
        } // if sonu
        if matches!(sehir.to_lowercase().as_str(), "q" | "çık" | "cik" | "exit") { // Çıkış komutlarından biri yazıldıysa...
            break; // ...döngüden çıkar
        } // if sonu
        if let Err(e) = sorgula(&client, &sehir, true) { // Etkileşimli modda sorgu yapar
            eprintln!("Hata: {e}"); // Hata olursa yazar ama programı kapatmaz
        } // if sonu
    } // loop sonu
    println!("Görüşmek üzere! 👋"); // Veda mesajı
} // main sonu
