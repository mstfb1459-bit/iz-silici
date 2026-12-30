//! Fotoğraf dosyaları: görüntüye hiç dokunmadan yalnız yanındaki bilgiler çıkarılır.

use crate::iz::{Engel, Izler, Ne};

type Cikti = Result<Vec<u8>, Engel>;

fn u32b(d: &[u8], i: usize) -> Option<usize> {
    Some(u32::from_be_bytes(d.get(i..i.checked_add(4)?)?.try_into().ok()?) as usize)
}
fn u16b(d: &[u8], i: usize) -> Option<usize> {
    Some(u16::from_be_bytes(d.get(i..i.checked_add(2)?)?.try_into().ok()?) as usize)
}
fn metin(d: &[u8]) -> String {
    match std::str::from_utf8(d) {
        Ok(s) => s.into(),
        Err(_) => d.iter().map(|&b| b as char).collect(),
    }
}

/// Fotoğraf makinesinin ya da telefonun yazdığı bilgiler. Fotoğrafın yönünü (1-8) verir.
pub fn exif(t: &[u8], z: &mut Izler) -> u16 {
    let kucuk = match t.get(..4) {
        Some(b"II*\0") => true,
        Some(b"MM\0*") => false,
        _ => return 1,
    };
    let s16 = |d: &[u8], i: usize| d.get(i..i.wrapping_add(2)).map(|b| if kucuk { u16::from_le_bytes([b[0], b[1]]) } else { u16::from_be_bytes([b[0], b[1]]) });
    let s32 = |d: &[u8], i: usize| {
        d.get(i..i.wrapping_add(4)).map(|b| {
            let b = [b[0], b[1], b[2], b[3]];
            if kucuk { u32::from_le_bytes(b) } else { u32::from_be_bytes(b) }
        })
    };
    // (etiket, adet, veri), sonraki dizinin yeri
    let dizin = |yer: u32| -> (Vec<(u16, usize, &[u8])>, u32) {
        let (y, mut l) = (yer as usize, vec![]);
        let n = if y < 8 { 0 } else { s16(t, y).unwrap_or(0) as usize };
        for i in 0..n {
            let b = y + 2 + i * 12;
            let (Some(e), Some(tur), Some(adet), Some(deger)) = (s16(t, b), s16(t, b + 2), s32(t, b + 4), s32(t, b + 8)) else { break };
            let boy = [0usize, 1, 1, 2, 4, 8, 1, 1, 2, 4, 8, 4, 8].get(tur as usize).copied().unwrap_or(0).saturating_mul(adet as usize);
            let bas = if boy <= 4 { b + 8 } else { deger as usize };
            l.push((e, boy, t.get(bas..bas.saturating_add(boy)).unwrap_or(&[])));
        }
        let sonraki = if n > 0 { s32(t, y + 2 + n * 12).unwrap_or(0) } else { 0 };
        (l, sonraki)
    };
    let genis = |d: &[u8]| String::from_utf16_lossy(&d.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect::<Vec<_>>());
    let oran = |d: &[u8], i: usize| Some(s32(d, i * 8)? as f64 / (s32(d, i * 8 + 4)? as f64).max(1.0));

    let (ana, ikinci) = dizin(s32(t, 4).unwrap_or(0));
    let (mut yon, mut marka, mut model, mut cekim) = (1, String::new(), String::new(), 0);
    let mut sirala = vec![];
    for (e, _, d) in &ana {
        match e {
            0x0112 => yon = s16(d, 0).filter(|y| (1..=8).contains(y)).unwrap_or(1),
            0x010F => marka = metin(d).trim_matches(['\0', ' ']).into(),
            0x0110 => model = metin(d).trim_matches(['\0', ' ']).into(),
            0x0131 => z.metin(Ne::Program, &metin(d)),
            0x0132 => z.metin(Ne::Tarih, &metin(d)),
            0x013B | 0x8298 => z.metin(Ne::Kisi, &metin(d)),
            0x013C => z.metin(Ne::Cihaz, &metin(d)),
            0x010E => z.metin(Ne::Not, &metin(d)),
            0x9C9D => z.metin(Ne::Kisi, &genis(d)),
            0x9C9B => z.metin(Ne::Baslik, &genis(d)),
            0x9C9C | 0x9C9E | 0x9C9F => z.metin(Ne::Not, &genis(d)),
            0x8769 | 0x8825 => sirala.push((*e, s32(d, 0).unwrap_or(0))),
            // Yalnız görüntünün nasıl saklandığını anlatanlar
            0x0100..=0x0106 | 0x0111..=0x011C | 0x0128 | 0x0211..=0x0214 => {}
            _ => cekim += 1,
        }
    }
    // Model adı çoğu zaman markayı da içerir.
    let cihaz = if model.to_lowercase().starts_with(&marka.to_lowercase()) { model } else { format!("{marka} {model}") };
    z.metin(Ne::Cihaz, &cihaz);
    for (e, yer) in sirala {
        let l = dizin(yer).0;
        if e == 0x8825 {
            let al = |n: u16| l.iter().find(|x| x.0 == n).map(|x| x.2);
            let derece = |n: u16, eksi: u8| {
                let d = al(n + 1)?;
                let v = oran(d, 0)? + oran(d, 1).unwrap_or(0.0) / 60.0 + oran(d, 2).unwrap_or(0.0) / 3600.0;
                Some(if al(n).is_some_and(|r| r.first() == Some(&eksi)) { -v } else { v })
            };
            if let (Some(a), Some(b)) = (derece(1, b'S'), derece(3, b'W')) {
                z.konum(a, b);
            } else if l.iter().any(|x| x.0 != 0 && !x.2.iter().all(|b| *b == 0)) {
                cekim += l.len() as u64;
            }
            continue;
        }
        for (e, boy, d) in l {
            match e {
                0x9003 | 0x9004 => z.metin(Ne::Tarih, &metin(d)),
                0xA430 => z.metin(Ne::Kisi, &metin(d)),
                0xA431 | 0xA435 => z.metin(Ne::Seri, &metin(d)),
                0xA434 => z.metin(Ne::Cihaz, &metin(d)),
                0x927C => z.bayt(Ne::Gizli, boy),
                0x9286 => {
                    let m = d.get(8..).unwrap_or(&[]);
                    z.metin(Ne::Not, &if d.starts_with(b"UNICODE") { if kucuk { genis(m) } else { String::from_utf16_lossy(&m.chunks_exact(2).map(|b| u16::from_be_bytes([b[0], b[1]])).collect::<Vec<_>>()) } } else { metin(m) });
                }
                0x9000 | 0x9101 | 0xA000..=0xA003 | 0xA005 => {}
                _ => cekim += 1,
            }
        }
    }
    if ikinci > 0 {
        if let Some(b) = dizin(ikinci).0.iter().find(|x| x.0 == 0x0202).and_then(|x| s32(x.2, 0)) {
            z.bayt(Ne::Onizleme, b as usize);
        }
    }
    z.sayi(Ne::Cekim, cekim);
    yon
}

/// Fotoğraf yan dönmesin diye yalnız yön bilgisini taşıyan en küçük kayıt.
fn yon_exif(yon: u16) -> Vec<u8> {
    let mut v = b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0".to_vec();
    v.extend(yon.to_le_bytes());
    v.extend([0; 6]);
    v
}

/// Düzenleme programlarının bıraktığı kayıt (XMP).
pub fn xmp(d: &[u8], z: &mut Izler) {
    let s = metin(d);
    if s.trim_matches(|c: char| c.is_whitespace() || c == '\0').is_empty() {
        return;
    }
    let al = |ad: &str| -> Option<String> {
        if let Some(i) = s.find(&format!("{ad}=\"")) {
            return s[i + ad.len() + 2..].split('"').next().map(coz);
        }
        let i = s.find(&format!("<{ad}"))?;
        let ic = &s[i..i + s[i..].find(&format!("</{ad}"))?];
        // <ad><rdf:Alt><rdf:li>değer</rdf:li>… biçiminde en içteki yazı
        ic.split('>').skip(1).map(|p| p.split('<').next().unwrap_or("").trim()).find(|p| !p.is_empty()).map(coz)
    };
    for (ad, ne) in [
        ("dc:creator", Ne::Kisi),
        ("photoshop:Credit", Ne::Kisi),
        ("pdf:Author", Ne::Kisi),
        ("dc:title", Ne::Baslik),
        ("dc:description", Ne::Not),
        ("xmp:CreatorTool", Ne::Program),
        ("pdf:Producer", Ne::Program),
        ("xmp:CreateDate", Ne::Tarih),
        ("photoshop:DateCreated", Ne::Tarih),
        ("photoshop:City", Ne::Konum),
    ] {
        if let Some(m) = al(ad) {
            z.metin(ne, &m);
        }
    }
    let derece = |m: String| -> Option<f64> {
        let son = m.chars().last()?;
        let mut p = m.trim_end_matches(|c: char| c.is_alphabetic()).split(',').map(|x| x.trim().parse::<f64>());
        let v = p.next()?.ok()? + p.next().and_then(|x| x.ok()).unwrap_or(0.0) / 60.0 + p.next().and_then(|x| x.ok()).unwrap_or(0.0) / 3600.0;
        Some(if matches!(son, 'S' | 'W') { -v } else { v })
    };
    if let (Some(a), Some(b)) = (al("exif:GPSLatitude").and_then(derece), al("exif:GPSLongitude").and_then(derece)) {
        z.konum(a, b);
    }
    z.bayt(Ne::Duzenleme, d.len());
}

/// XML içindeki &amp; gibi yazılışları çözer.
pub fn coz(s: &str) -> String {
    let mut c = s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'");
    while let Some(i) = c.find("&#") {
        let Some(j) = c[i..].find(';') else { break };
        let n = &c[i + 2..i + j];
        let k = n.strip_prefix('x').map_or_else(|| n.parse().ok(), |h| u32::from_str_radix(h, 16).ok());
        c.replace_range(i..i + j + 1, &k.and_then(char::from_u32).map(String::from).unwrap_or_default());
    }
    c.replace("&amp;", "&")
}

/// Basın etiketleri (IPTC): yazan, şehir, açıklama.
fn iptc(d: &[u8], z: &mut Izler) {
    let mut i = 0;
    while i + 5 <= d.len() && d[i] == 0x1C {
        let n = u16b(d, i + 3).unwrap_or(0);
        let v = metin(d.get(i + 5..i + 5 + n).unwrap_or(&[]));
        if d[i + 1] == 2 {
            match d[i + 2] {
                80 | 110 | 116 | 122 => z.metin(Ne::Kisi, &v),
                90 | 95 | 101 => z.metin(Ne::Konum, &v),
                5 | 105 => z.metin(Ne::Baslik, &v),
                120 | 25 => z.metin(Ne::Not, &v),
                55 => z.metin(Ne::Tarih, &v),
                _ => {}
            }
        }
        i += 5 + n;
    }
}
fn photoshop(d: &[u8], z: &mut Izler) {
    let mut i = 0;
    while d.get(i..i + 4) == Some(b"8BIM") {
        let ad = (d.get(i + 6).copied().unwrap_or(0) as usize + 2) & !1;
        let Some(n) = u32b(d, i + 6 + ad) else { break };
        let bas = i + 10 + ad;
        let v = d.get(bas..bas.saturating_add(n)).unwrap_or(&[]);
        if u16b(d, i + 4) == Some(0x0404) {
            iptc(v, z);
        }
        i = bas.saturating_add(n + (n & 1));
    }
    z.bayt(Ne::Duzenleme, d.len());
}

pub fn jpeg(d: &[u8], z: &mut Izler) -> Cikti {
    let (mut cik, mut i, mut yon, mut goruldu) = (Vec::with_capacity(d.len()), 2, 1, false);
    loop {
        if d.get(i) != Some(&0xFF) {
            return Err(Engel::Bozuk);
        }
        while d.get(i + 1) == Some(&0xFF) {
            i += 1;
        }
        let m = *d.get(i + 1).ok_or(Engel::Bozuk)?;
        if m == 0xD9 {
            cik.extend([0xFF, 0xD9]);
            i += 2;
            break;
        }
        if m == 1 || (0xD0..=0xD8).contains(&m) {
            cik.extend([0xFF, m]);
            i += 2;
            continue;
        }
        let n = u16b(d, i + 2).filter(|n| *n >= 2).ok_or(Engel::Bozuk)?;
        let parca = d.get(i..i + 2 + n).ok_or(Engel::Bozuk)?;
        let v = &parca[4..];
        let mut kalsin = true;
        match m {
            0xE0 if v.starts_with(b"JFIF\0") => {}
            0xE2 if v.starts_with(b"ICC_PROFILE\0") => {}
            0xEE if v.starts_with(b"Adobe") => {}
            0xE1 => {
                kalsin = false;
                if let Some(t) = v.strip_prefix(b"Exif\0") {
                    yon = exif(t.get(1..).unwrap_or(&[]), z);
                } else if let Some(x) = v.strip_prefix(b"http://ns.adobe.com/xap/1.0/\0") {
                    xmp(x, z);
                } else {
                    z.bayt(Ne::Duzenleme, v.len());
                }
            }
            0xED => {
                kalsin = false;
                photoshop(v.strip_prefix(b"Photoshop 3.0\0").unwrap_or(v), z);
            }
            0xE0..=0xEF => {
                kalsin = false;
                z.bayt(Ne::Gizli, v.len());
            }
            0xFE => {
                kalsin = false;
                z.metin(Ne::Not, &metin(v));
            }
            _ => {}
        }
        if kalsin {
            cik.extend(parca);
        }
        i += 2 + n;
        if m == 0xDA {
            goruldu = true;
            // Görüntünün kendisi: bir sonraki işarete kadar aynen kopyalanır.
            let bas = i;
            while i < d.len() && !(d[i] == 0xFF && !matches!(d.get(i + 1), Some(0) | Some(0xD0..=0xD7))) {
                i += 1;
            }
            cik.extend(&d[bas..i.min(d.len())]);
            if i + 1 >= d.len() {
                // Sonu eksik fotoğraf: olduğu kadarı kalır.
                cik.extend([0xFF, 0xD9]);
                i = d.len();
                break;
            }
        }
    }
    if !goruldu {
        return Err(Engel::Bozuk);
    }
    artik(d, i, z);
    let mut son = vec![0xFF, 0xD8];
    // JFIF başlığı varsa en önde kalmalı.
    let jfif = if cik.get(..2) == Some(&[0xFF, 0xE0]) { 2 + u16b(&cik, 2).unwrap_or(0) } else { 0 };
    son.extend(&cik[..jfif]);
    if yon != 1 {
        let e = yon_exif(yon);
        son.extend([0xFF, 0xE1]);
        son.extend((e.len() as u16 + 8).to_be_bytes());
        son.extend(b"Exif\0\0");
        son.extend(e);
    }
    son.extend(&cik[jfif..]);
    Ok(son)
}

pub fn png(d: &[u8], z: &mut Izler) -> Cikti {
    const KALAN: &[&[u8]] = &[b"tRNS", b"gAMA", b"cHRM", b"sRGB", b"iCCP", b"sBIT", b"pHYs", b"bKGD", b"hIST", b"cICP", b"mDCV", b"cLLI", b"sPLT", b"acTL", b"fcTL", b"fdAT"];
    let (mut cik, mut i, mut yon) = (d[..8].to_vec(), 8, 1);
    loop {
        let n = u32b(d, i).ok_or(Engel::Bozuk)?;
        let son = i.checked_add(n).and_then(|x| x.checked_add(12)).ok_or(Engel::Bozuk)?;
        let parca = d.get(i..son).ok_or(Engel::Bozuk)?;
        let (t, v) = (&parca[4..8], &parca[8..8 + n]);
        i = son;
        if t[0].is_ascii_uppercase() || KALAN.contains(&t) {
            // Yön bilgisi, renk tablosu gibi görüntüden önce yer almalı.
            if t == b"IDAT" && yon != 1 {
                let mut p = b"eXIf".to_vec();
                p.extend(yon_exif(yon));
                cik.extend((p.len() as u32 - 4).to_be_bytes());
                let k = corseus_ortak::ofis::crc32(&p);
                cik.extend(p);
                cik.extend(k.to_be_bytes());
                yon = 1;
            }
            cik.extend(parca);
            if t == b"IEND" {
                break;
            }
            continue;
        }
        match t {
            b"eXIf" => yon = exif(v, z),
            b"tIME" if n >= 7 => z.metin(Ne::Tarih, &format!("{:04}{:02}{:02}{:02}{:02}", u16b(v, 0).unwrap_or(0), v[2], v[3], v[4], v[5])),
            b"tEXt" | b"zTXt" | b"iTXt" => {
                let j = v.iter().position(|b| *b == 0).unwrap_or(v.len());
                let (ad, mut m) = (metin(&v[..j]), v.get(j + 1..).unwrap_or(&[]).to_vec());
                let ac = |x: &[u8]| miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(x, 8 << 20).unwrap_or_default();
                if t == b"zTXt" {
                    m = ac(m.get(1..).unwrap_or(&[]));
                } else if t == b"iTXt" {
                    let sikisik = m.first() == Some(&1);
                    // sıkıştırma (2 bayt), dil\0, çeviri\0, yazı
                    let p: Vec<&[u8]> = m.get(2..).unwrap_or(&[]).splitn(3, |b| *b == 0).collect();
                    m = p.get(2).map_or(vec![], |x| if sikisik { ac(x) } else { x.to_vec() });
                }
                let y = metin(&m);
                match ad.to_lowercase().as_str() {
                    "xml:com.adobe.xmp" => xmp(&m, z),
                    "author" | "artist" | "copyright" => z.metin(Ne::Kisi, &y),
                    "software" | "source" => z.metin(Ne::Program, &y),
                    "creation time" | "date:create" | "date:modify" | "date:timestamp" => z.metin(Ne::Tarih, &y),
                    "title" => z.metin(Ne::Baslik, &y),
                    a if a.starts_with("raw profile") => z.bayt(Ne::Duzenleme, m.len()),
                    _ if y.trim().is_empty() => z.bayt(Ne::Gizli, v.len()),
                    _ => z.metin(Ne::Not, &format!("{ad}: {y}")),
                }
            }
            _ => z.bayt(Ne::Gizli, n),
        }
    }
    artik(d, i, z);
    Ok(cik)
}

pub fn webp(d: &[u8], z: &mut Izler) -> Cikti {
    let al = |i: usize| Some(u32::from_le_bytes(d.get(i..i + 4)?.try_into().ok()?) as usize);
    let son = al(4).and_then(|n| n.checked_add(8)).ok_or(Engel::Bozuk)?.min(d.len());
    let (mut cik, mut i, mut yon) = (d[..12].to_vec(), 12, 1);
    while i + 8 <= son {
        let n = al(i + 4).ok_or(Engel::Bozuk)?;
        let v = d.get(i + 8..i.saturating_add(8).saturating_add(n)).ok_or(Engel::Bozuk)?;
        match &d[i..i + 4] {
            b"EXIF" => yon = exif(v.strip_prefix(b"Exif\0\0").unwrap_or(v), z),
            b"XMP " => xmp(v, z),
            b"VP8 " | b"VP8L" | b"VP8X" | b"ANIM" | b"ANMF" | b"ALPH" | b"ICCP" => {
                cik.extend(&d[i..i + 8 + n]);
                if n & 1 == 1 {
                    cik.push(0);
                }
            }
            _ => z.bayt(Ne::Gizli, n),
        }
        i += 8 + n + (n & 1);
    }
    artik(d, son, z);
    if cik.get(12..16) == Some(b"VP8X") {
        cik[20] &= !0x0C;
        if yon != 1 {
            let e = yon_exif(yon);
            cik[20] |= 0x08;
            cik.extend(b"EXIF");
            cik.extend((e.len() as u32).to_le_bytes());
            cik.extend(e);
        }
    }
    let b = (cik.len() as u32 - 8).to_le_bytes();
    cik[4..8].copy_from_slice(&b);
    Ok(cik)
}

/// iPhone fotoğrafı (HEIC) ve AVIF. Dosyanın düzeni kaymasın diye bilgi yerinde boşaltılır.
pub fn heic(d: &[u8], z: &mut Izler) -> Cikti {
    /// (tür, kutunun başı, içinin başı, sonu)
    fn kutular(d: &[u8], mut i: usize, son: usize) -> Option<Vec<([u8; 4], usize, usize, usize)>> {
        let mut l = vec![];
        while i + 8 <= son {
            let (mut n, mut ic) = (u32b(d, i)?, i + 8);
            if n == 1 {
                n = usize::try_from(u64::from_be_bytes(d.get(i + 8..i + 16)?.try_into().ok()?)).ok()?;
                ic += 8;
            } else if n == 0 {
                n = son - i;
            }
            let bit = i.checked_add(n).filter(|b| *b <= son && *b >= ic)?;
            l.push((d[i + 4..i + 8].try_into().ok()?, i, ic, bit));
            i = bit;
        }
        Some(l)
    }
    fn bul(d: &[u8], cik: &mut [u8], z: &mut Izler) -> Option<()> {
        let ust = kutular(d, 0, d.len())?;
        for (t, bas, ic, son) in &ust {
            if !matches!(t, b"ftyp" | b"meta" | b"mdat" | b"free" | b"skip" | b"idat" | b"moov" | b"moof" | b"styp") {
                z.bayt(Ne::Ek, son - ic);
                cik[bas + 4..bas + 8].copy_from_slice(b"free");
                cik[*ic..*son].fill(0);
            }
        }
        let m = ust.iter().find(|k| &k.0 == b"meta")?;
        let alt = kutular(d, m.2 + 4, m.3)?;
        let kutu = |t: &[u8; 4]| alt.iter().find(|k| &k.0 == t);
        // Hangi parça bilgi taşıyor?
        let i = kutu(b"iinf")?;
        let mut parca: Vec<(usize, bool)> = vec![];
        for (t, _, ic, son) in kutular(d, i.2 + if d[i.2] == 0 { 6 } else { 8 }, i.3)? {
            if &t != b"infe" || d[ic] < 2 {
                continue;
            }
            let (no, k) = if d[ic] == 2 { (u16b(d, ic + 4)?, ic + 8) } else { (u32b(d, ic + 4)?, ic + 10) };
            match d.get(k..(k + 4).min(son))? {
                b"Exif" => parca.push((no, true)),
                b"mime" => parca.push((no, false)),
                _ => {}
            }
        }
        // Parçaların dosyadaki yeri
        let l = kutu(b"iloc")?;
        let v = *d.get(l.2)?;
        let (a, b) = (*d.get(l.2 + 4)?, *d.get(l.2 + 5)?);
        let (yer_b, uz_b, taban_b, sira_b) = ((a >> 4) as usize, (a & 15) as usize, (b >> 4) as usize, if v > 0 { (b & 15) as usize } else { 0 });
        let mut p = l.2 + 6;
        let mut oku = |n: usize| -> Option<usize> {
            let x = d.get(p..p + n)?.iter().try_fold(0usize, |t, b| t.checked_mul(256)?.checked_add(*b as usize));
            p += n;
            x
        };
        let no_b = if v < 2 { 2 } else { 4 };
        for _ in 0..oku(no_b)? {
            let no = oku(no_b)?;
            let nerede = if v > 0 { oku(2)? & 15 } else { 0 };
            oku(2)?;
            let taban = oku(taban_b)?;
            let hangi = parca.iter().find(|x| x.0 == no);
            for _ in 0..oku(2)? {
                oku(sira_b)?;
                let (y, n) = (oku(yer_b)?, oku(uz_b)?);
                let Some((_, ex)) = hangi else { continue };
                let ek = match nerede {
                    0 => 0,
                    1 => kutu(b"idat")?.2,
                    _ => return None,
                };
                let bas = ek.checked_add(taban)?.checked_add(y)?;
                let son = bas.checked_add(n).filter(|s| *s <= d.len())?;
                let v = &d[bas..son];
                if *ex {
                    let t = 4 + u32b(v, 0)?;
                    exif(v.get(t..).unwrap_or(&[]), z);
                    cik[bas..son].fill(0);
                    if n >= 18 {
                        cik[bas + 4..bas + 12].copy_from_slice(b"II*\0\x08\0\0\0");
                    }
                } else {
                    xmp(v, z);
                    cik[bas..son].fill(b' ');
                }
            }
        }
        Some(())
    }
    let mut cik = d.to_vec();
    bul(d, &mut cik, z).ok_or(Engel::Bozuk)?;
    Ok(cik)
}

/// Resmin bittiği yerden sonrası. Birkaç baytlık boş dolgu iz sayılmaz, yine de atılır.
fn artik(d: &[u8], i: usize, z: &mut Izler) {
    let k = d.get(i..).unwrap_or_default();
    if k.len() > 4 && k.iter().any(|b| *b != 0) {
        z.bayt(Ne::Ek, k.len());
    }
}
