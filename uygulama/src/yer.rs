//! Koordinatın yakınındaki şehir. İnternete sormadan, küçük bir listeden bulunur.

use corseus_ortak::dil::ingilizce;

/// Enlem, boylam, Türkçe ad, İngilizce ad (boşsa aynı).
const SEHIR: &[(f32, f32, &str, &str)] = &[
    (37.00, 35.32, "Adana", ""), (37.76, 38.28, "Adıyaman", ""), (38.76, 30.54, "Afyonkarahisar", ""), (39.72, 43.05, "Ağrı", ""), (38.37, 34.03, "Aksaray", ""),
    (40.65, 35.83, "Amasya", ""), (39.93, 32.86, "Ankara", ""), (36.90, 30.70, "Antalya", ""), (41.11, 42.70, "Ardahan", ""), (41.18, 41.82, "Artvin", ""),
    (37.85, 27.85, "Aydın", ""), (39.65, 27.88, "Balıkesir", ""), (41.64, 32.34, "Bartın", ""), (37.88, 41.13, "Batman", ""), (40.26, 40.22, "Bayburt", ""),
    (40.14, 29.98, "Bilecik", ""), (38.88, 40.50, "Bingöl", ""), (38.40, 42.11, "Bitlis", ""), (40.74, 31.61, "Bolu", ""), (37.72, 30.29, "Burdur", ""),
    (40.19, 29.06, "Bursa", ""), (40.15, 26.41, "Çanakkale", ""), (40.60, 33.62, "Çankırı", ""), (40.55, 34.95, "Çorum", ""), (37.77, 29.09, "Denizli", ""),
    (37.91, 40.24, "Diyarbakır", ""), (40.84, 31.16, "Düzce", ""), (41.68, 26.56, "Edirne", ""), (38.68, 39.22, "Elazığ", ""), (39.75, 39.49, "Erzincan", ""),
    (39.91, 41.28, "Erzurum", ""), (39.78, 30.52, "Eskişehir", ""), (37.07, 37.38, "Gaziantep", ""), (40.91, 38.39, "Giresun", ""), (40.46, 39.48, "Gümüşhane", ""),
    (37.57, 43.74, "Hakkâri", ""), (36.20, 36.16, "Hatay", ""), (39.92, 44.05, "Iğdır", ""), (37.76, 30.55, "Isparta", ""), (41.01, 28.98, "İstanbul", "Istanbul"),
    (38.42, 27.14, "İzmir", "Izmir"), (37.58, 36.93, "Kahramanmaraş", ""), (41.20, 32.63, "Karabük", ""), (37.18, 33.22, "Karaman", ""), (40.60, 43.10, "Kars", ""),
    (41.39, 33.78, "Kastamonu", ""), (38.73, 35.49, "Kayseri", ""), (36.72, 37.12, "Kilis", ""), (39.85, 33.51, "Kırıkkale", ""), (41.74, 27.22, "Kırklareli", ""),
    (39.15, 34.16, "Kırşehir", ""), (40.77, 29.94, "Kocaeli", ""), (37.87, 32.48, "Konya", ""), (39.42, 29.98, "Kütahya", ""), (38.35, 38.31, "Malatya", ""),
    (38.61, 27.43, "Manisa", ""), (37.31, 40.74, "Mardin", ""), (36.81, 34.64, "Mersin", ""), (37.22, 28.36, "Muğla", ""), (38.74, 41.49, "Muş", ""),
    (38.62, 34.71, "Nevşehir", ""), (37.97, 34.68, "Niğde", ""), (40.98, 37.88, "Ordu", ""), (37.07, 36.25, "Osmaniye", ""), (41.02, 40.52, "Rize", ""),
    (40.78, 30.40, "Sakarya", ""), (41.29, 36.33, "Samsun", ""), (37.93, 41.94, "Siirt", ""), (42.03, 35.15, "Sinop", ""), (39.75, 37.02, "Sivas", ""),
    (37.16, 38.79, "Şanlıurfa", ""), (37.52, 42.46, "Şırnak", ""), (40.98, 27.51, "Tekirdağ", ""), (40.31, 36.55, "Tokat", ""), (41.00, 39.72, "Trabzon", ""),
    (39.11, 39.55, "Tunceli", ""), (38.68, 29.41, "Uşak", ""), (38.49, 43.38, "Van", ""), (40.65, 29.27, "Yalova", ""), (39.82, 34.81, "Yozgat", ""), (41.45, 31.79, "Zonguldak", ""),
    (37.03, 27.43, "Bodrum", ""), (36.54, 32.00, "Alanya", ""), (36.62, 29.12, "Fethiye", ""), (35.19, 33.38, "Lefkoşa", "Nicosia"),
    (51.51, -0.13, "Londra", "London"), (53.48, -2.24, "Manchester", ""), (55.95, -3.19, "Edinburgh", ""), (53.35, -6.26, "Dublin", ""), (48.86, 2.35, "Paris", ""),
    (45.76, 4.84, "Lyon", ""), (43.30, 5.37, "Marsilya", "Marseille"), (52.52, 13.40, "Berlin", ""), (53.55, 9.99, "Hamburg", ""), (48.14, 11.58, "Münih", "Munich"),
    (50.94, 6.96, "Köln", "Cologne"), (50.11, 8.68, "Frankfurt", ""), (52.37, 4.90, "Amsterdam", ""), (50.85, 4.35, "Brüksel", "Brussels"), (47.38, 8.54, "Zürih", "Zurich"),
    (48.21, 16.37, "Viyana", "Vienna"), (50.08, 14.44, "Prag", "Prague"), (52.23, 21.01, "Varşova", "Warsaw"), (47.50, 19.04, "Budapeşte", "Budapest"), (44.43, 26.10, "Bükreş", "Bucharest"),
    (42.70, 23.32, "Sofya", "Sofia"), (37.98, 23.73, "Atina", "Athens"), (40.64, 22.94, "Selanik", "Thessaloniki"), (41.90, 12.50, "Roma", "Rome"), (45.46, 9.19, "Milano", "Milan"),
    (40.85, 14.27, "Napoli", "Naples"), (40.42, -3.70, "Madrid", ""), (41.39, 2.17, "Barselona", "Barcelona"), (38.72, -9.14, "Lizbon", "Lisbon"), (55.68, 12.57, "Kopenhag", "Copenhagen"),
    (59.33, 18.07, "Stockholm", ""), (59.91, 10.75, "Oslo", ""), (60.17, 24.94, "Helsinki", ""), (55.76, 37.62, "Moskova", "Moscow"), (59.93, 30.34, "St. Petersburg", ""),
    (50.45, 30.52, "Kiev", "Kyiv"), (44.79, 20.45, "Belgrad", "Belgrade"), (43.86, 18.41, "Saraybosna", "Sarajevo"), (42.00, 21.43, "Üsküp", "Skopje"), (41.72, 44.78, "Tiflis", "Tbilisi"),
    (40.41, 49.87, "Bakü", "Baku"), (35.69, 51.39, "Tahran", "Tehran"), (33.31, 44.37, "Bağdat", "Baghdad"), (33.51, 36.29, "Şam", "Damascus"), (33.89, 35.50, "Beyrut", "Beirut"),
    (30.04, 31.24, "Kahire", "Cairo"), (24.71, 46.68, "Riyad", "Riyadh"), (21.39, 39.86, "Mekke", "Mecca"), (24.47, 39.61, "Medine", "Medina"), (25.20, 55.27, "Dubai", ""),
    (25.29, 51.53, "Doha", ""), (41.30, 69.24, "Taşkent", "Tashkent"), (43.24, 76.89, "Almatı", "Almaty"), (28.61, 77.21, "Yeni Delhi", "New Delhi"), (19.08, 72.88, "Mumbai", ""),
    (24.86, 67.00, "Karaçi", "Karachi"), (23.81, 90.41, "Dakka", "Dhaka"), (13.76, 100.50, "Bangkok", ""), (1.35, 103.82, "Singapur", "Singapore"), (3.14, 101.69, "Kuala Lumpur", ""),
    (-6.21, 106.85, "Cakarta", "Jakarta"), (14.60, 120.98, "Manila", ""), (10.82, 106.63, "Ho Chi Minh", "Ho Chi Minh City"), (22.32, 114.17, "Hong Kong", ""), (31.23, 121.47, "Şanghay", "Shanghai"),
    (39.90, 116.41, "Pekin", "Beijing"), (37.57, 126.98, "Seul", "Seoul"), (35.68, 139.69, "Tokyo", ""), (34.69, 135.50, "Osaka", ""), (-33.87, 151.21, "Sidney", "Sydney"),
    (-37.81, 144.96, "Melbourne", ""), (-36.85, 174.76, "Auckland", ""), (40.71, -74.01, "New York", ""), (42.36, -71.06, "Boston", ""), (38.91, -77.04, "Washington", ""),
    (25.76, -80.19, "Miami", ""), (41.88, -87.63, "Chicago", ""), (29.76, -95.37, "Houston", ""), (32.78, -96.80, "Dallas", ""), (39.74, -104.99, "Denver", ""),
    (36.17, -115.14, "Las Vegas", ""), (34.05, -118.24, "Los Angeles", ""), (37.77, -122.42, "San Francisco", ""), (47.61, -122.33, "Seattle", ""), (43.65, -79.38, "Toronto", ""),
    (45.50, -73.57, "Montreal", ""), (49.28, -123.12, "Vancouver", ""), (19.43, -99.13, "Meksiko", "Mexico City"), (4.71, -74.07, "Bogota", ""), (-12.05, -77.04, "Lima", ""),
    (-33.45, -70.67, "Santiago", ""), (-34.60, -58.38, "Buenos Aires", ""), (-23.55, -46.63, "São Paulo", ""), (-22.91, -43.17, "Rio de Janeiro", ""), (6.52, 3.38, "Lagos", ""),
    (-1.29, 36.82, "Nairobi", ""), (-26.20, 28.05, "Johannesburg", ""), (-33.92, 18.42, "Cape Town", ""), (33.57, -7.59, "Kazablanka", "Casablanca"), (36.75, 3.06, "Cezayir", "Algiers"), (36.81, 10.18, "Tunus", "Tunis"),
];

/// 120 km içindeki en yakın şehir ve uzaklığı.
pub fn yakin(en: f64, boy: f64) -> Option<(&'static str, u32)> {
    let km = |s: &(f32, f32, &str, &str)| {
        let (a, b) = (en.to_radians(), (s.0 as f64).to_radians());
        let (x, y) = ((a - b) / 2.0, (boy - s.1 as f64).to_radians() / 2.0);
        2.0 * 6371.0 * (x.sin().powi(2) + a.cos() * b.cos() * y.sin().powi(2)).sqrt().min(1.0).asin()
    };
    let (k, s) = SEHIR.iter().map(|s| (km(s), s)).min_by(|a, b| a.0.total_cmp(&b.0))?;
    (k < 120.0).then(|| (if ingilizce() && !s.3.is_empty() { s.3 } else { s.2 }, k.round() as u32))
}
