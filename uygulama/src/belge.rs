//! Belgeler: Word, Excel, PowerPoint, LibreOffice ve PDF. Yazının kendisine dokunulmaz.

use crate::{
    foto::{self, coz},
    iz::{Engel, Izler, Ne},
};
use lopdf::{Dictionary, Document, Object};
use std::io::{Cursor, Read, Write};
use zip::{write::SimpleFileOptions, ZipArchive, ZipWriter};

/// Silinen adların yerine yazılan (Word'ün kendi temizliği de bunu yazar).
const YAZAR: &str = "Author";
/// Tek parçanın açılmış en büyük hâli; şişirilmiş dosya belleği doldurmasın.
const SINIR: u64 = 400 << 20;

/// `yer`, bir etiketin içinde mi (yazının içinde değil)?
fn etikette(x: &str, yer: usize) -> bool {
    matches!((x[..yer].rfind('<'), x[..yer].rfind('>')), (Some(a), Some(b)) if a > b) || (x[..yer].contains('<') && !x[..yer].contains('>'))
}
/// ` ad="değer"` biçimindeki bütün özelliklerin değerini değiştirir ya da (yeni yoksa) özelliği kaldırır.
fn ozellik(x: &mut String, ad: &str, yeni: Option<&str>, bulunan: &mut Vec<String>) {
    let ara = format!(" {ad}=");
    if !x.contains(&ara) {
        return;
    }
    let (mut c, mut son) = (String::with_capacity(x.len()), 0);
    while let Some(i) = x[son..].find(&ara).map(|i| i + son) {
        let t = i + ara.len();
        let tirnak = x[t..].chars().next().filter(|q| matches!(q, '"' | '\''));
        let bit = tirnak.and_then(|q| x[t + 1..].find(q)).map(|b| t + 1 + b);
        let (Some(b), true) = (bit, etikette(x, i)) else {
            c += &x[son..t];
            son = t;
            continue;
        };
        c += &x[son..i];
        let deger = &x[t + 1..b];
        match yeni {
            Some(y) => {
                if deger != y && !deger.is_empty() {
                    bulunan.push(coz(deger));
                }
                c += &format!("{ara}\"{y}\"");
            }
            None => {}
        }
        son = b + 1;
    }
    c += &x[son..];
    *x = c;
}
/// `<ad …>yazı</ad>` öğelerinin yazısını değiştirir ya da (yeni yoksa) öğeyi kaldırır.
fn oge(x: &mut String, ad: &str, yeni: Option<&str>, bulunan: &mut Vec<String>) {
    let (ac, kapa) = (format!("<{ad}"), format!("</{ad}>"));
    let mut son = 0;
    while let Some(i) = x[son..].find(&ac).map(|i| i + son) {
        let Some(g) = x[i..].find('>').map(|g| i + g) else { return };
        if !matches!(x.as_bytes().get(i + ac.len()), Some(b'>' | b'/' | b' ' | b'\r' | b'\n' | b'\t')) || x[..g].ends_with('/') {
            son = g + 1;
            continue;
        }
        let Some(k) = x[g..].find(&kapa).map(|k| g + k) else { return };
        let v = &x[g + 1..k];
        if !v.trim().is_empty() && yeni != Some(v) {
            bulunan.push(coz(v));
        }
        match yeni {
            Some(y) => {
                x.replace_range(g + 1..k, y);
                son = g + 1 + y.len() + kapa.len();
            }
            None => {
                x.replace_range(i..k + kapa.len(), "");
                son = i;
            }
        }
    }
}

const BASLIK: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";

/// Belgenin içindeki tek parçayı temizler; değişmediyse `None`.
fn parca(ad: &str, veri: &[u8], z: &mut Izler) -> Option<Vec<u8>> {
    let alt = ad.to_lowercase();
    if [".jpg", ".jpeg", ".png", ".webp"].iter().any(|u| alt.ends_with(u)) {
        let y = crate::ayikla_foto(veri, z)?.ok()?;
        return (y != veri).then_some(y);
    }
    if !(alt.ends_with(".xml") || alt.ends_with(".rels")) {
        return None;
    }
    let mut x = std::str::from_utf8(veri).ok()?.to_string();
    let asil = x.clone();
    let mut al = |x: &mut String, liste: &[(&str, Ne)], yeni: Option<&str>| {
        for (t, ne) in liste {
            let mut b = vec![];
            oge(x, t, yeni, &mut b);
            for m in b {
                match ne {
                    Ne::Sure | Ne::Kayit => z.sayi(*ne, m.trim().parse().unwrap_or(0)),
                    _ => z.metin(*ne, &m),
                }
            }
        }
    };
    let mut kisi = vec![];
    match alt.as_str() {
        "docprops/core.xml" => {
            al(
                &mut x,
                &[
                    ("dc:creator", Ne::Kisi),
                    ("cp:lastModifiedBy", Ne::Kisi),
                    ("dcterms:created", Ne::Tarih),
                    ("dcterms:modified", Ne::Tarih),
                    ("cp:lastPrinted", Ne::Tarih),
                    ("cp:revision", Ne::Kayit),
                    ("dc:title", Ne::Baslik),
                    ("dc:subject", Ne::Not),
                    ("dc:description", Ne::Not),
                    ("cp:keywords", Ne::Not),
                    ("cp:category", Ne::Not),
                    ("cp:contentStatus", Ne::Not),
                ],
                None,
            );
            x = format!("{BASLIK}<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\"/>");
        }
        "docprops/app.xml" => {
            // Herkeste aynı olan şablon adı ile sürüm numarası sessizce silinir.
            x = x.replace("<Template>Normal.dotm</Template>", "").replace("<Template>Normal</Template>", "");
            oge(&mut x, "AppVersion", None, &mut vec![]);
            al(&mut x, &[("Company", Ne::Firma), ("Manager", Ne::Kisi), ("TotalTime", Ne::Sure), ("Template", Ne::Program), ("Application", Ne::Program), ("HyperlinkBase", Ne::Yol)], None);
        }
        "docprops/custom.xml" => {
            for p in x.split("<property ").skip(1) {
                let ad = p.split("name=\"").nth(1).and_then(|p| p.split('"').next()).unwrap_or("");
                let d = p.split('>').skip(1).map(|p| p.split('<').next().unwrap_or("").trim()).find(|p| !p.is_empty()).unwrap_or("");
                z.metin(Ne::Not, &coz(&format!("{ad}: {d}")));
            }
            x = format!("{BASLIK}<Properties xmlns=\"http://schemas.openxmlformats.org/officeDocument/2006/custom-properties\"/>");
        }
        "meta.xml" => {
            al(
                &mut x,
                &[
                    ("meta:initial-creator", Ne::Kisi),
                    ("dc:creator", Ne::Kisi),
                    ("meta:printed-by", Ne::Kisi),
                    ("meta:creation-date", Ne::Tarih),
                    ("dc:date", Ne::Tarih),
                    ("meta:editing-cycles", Ne::Kayit),
                    ("dc:title", Ne::Baslik),
                    ("dc:subject", Ne::Not),
                    ("dc:description", Ne::Not),
                    ("meta:keyword", Ne::Not),
                    ("meta:user-defined", Ne::Not),
                    ("meta:generator", Ne::Program),
                ],
                None,
            );
            x = format!("{BASLIK}<office:document-meta xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" office:version=\"1.3\"><office:meta/></office:document-meta>");
        }
        // LibreOffice: yorumlar ve izlenen değişiklikler
        "content.xml" | "styles.xml" => {
            oge(&mut x, "dc:creator", Some(YAZAR), &mut kisi);
            oge(&mut x, "meta:creator-initials", Some("A"), &mut vec![]);
            oge(&mut x, "dc:date", Some("1970-01-01T00:00:00"), &mut vec![]);
        }
        "xl/workbook.xml" => {
            let mut b = vec![];
            ozellik(&mut x, "url", Some(""), &mut b);
            b.iter().for_each(|m| z.metin(Ne::Yol, m));
            ozellik(&mut x, "userName", Some(YAZAR), &mut kisi);
        }
        "word/_rels/settings.xml.rels" => {
            // Belgenin şablonu, bilgisayardaki kullanıcı klasörünün adını taşır.
            if let (Some(i), true) = (x.find("Target=\"file:"), x.contains("/attachedTemplate\"")) {
                let b = x[i + 8..].find('"').map_or(i + 8, |b| i + 8 + b);
                if &x[i + 8..b] != "file:///Normal.dotm" {
                    z.metin(Ne::Yol, &coz(&x[i + 8..b]));
                    x.replace_range(i + 8..b, "file:///Normal.dotm");
                }
            }
        }
        a if a.starts_with("word/") && a.ends_with(".xml") => {
            for o in ["w:author", "w15:author"] {
                ozellik(&mut x, o, Some(YAZAR), &mut kisi);
            }
            ozellik(&mut x, "w:initials", Some("A"), &mut vec![]);
            for o in ["w:date", "w16du:dateUtc", "w16cex:dateUtc"] {
                ozellik(&mut x, o, None, &mut vec![]);
            }
            if a == "word/people.xml" {
                ozellik(&mut x, "w15:userId", Some(YAZAR), &mut kisi);
                x = format!("{BASLIK}<w15:people xmlns:w15=\"http://schemas.microsoft.com/office/word/2012/wordml\"/>");
            }
        }
        a if a.starts_with("xl/comments") || a.starts_with("xl/persons/") || a.starts_with("xl/threadedcomments/") || a.starts_with("xl/revisions/") => {
            oge(&mut x, "author", Some(YAZAR), &mut kisi);
            for o in ["displayName", "userId", "userName"] {
                ozellik(&mut x, o, Some(YAZAR), &mut kisi);
            }
        }
        a if a.starts_with("ppt/commentauthors") || a == "ppt/authors.xml" => {
            for (o, y) in [("name", YAZAR), ("userId", YAZAR), ("initials", "A")] {
                ozellik(&mut x, o, Some(y), &mut kisi);
            }
        }
        _ => {}
    }
    kisi.retain(|k| k.chars().count() > 1);
    kisi.iter().for_each(|k| z.metin(Ne::Kisi, k));
    (x != asil).then(|| x.into_bytes())
}

/// Office ve LibreOffice belgesi: değişmeyen parçalar olduğu gibi kopyalanır.
pub fn ofis(d: &[u8], z: &mut Izler) -> Result<Vec<u8>, Engel> {
    let b = |_| Engel::Bozuk;
    let mut a = ZipArchive::new(Cursor::new(d)).map_err(b)?;
    let adlar: Vec<String> = a.file_names().map(|a| a.map(|a| a.to_string())).collect::<Result<_, _>>().map_err(b)?;
    let var = |x: &str| adlar.iter().any(|a| a == x);
    if !var("[Content_Types].xml") && !(var("mimetype") && var("content.xml")) {
        return Err(Engel::Tanimadim);
    }
    if adlar.iter().any(|a| a.starts_with("_xmlsignatures/") || a == "META-INF/documentsignatures.xml") {
        return Err(Engel::Imza);
    }
    let mut w = ZipWriter::new(Cursor::new(Vec::with_capacity(d.len())));
    for i in 0..a.len() {
        let mut f = a.by_index(i).map_err(b)?;
        if f.encrypted() {
            return Err(Engel::Parola);
        }
        let ad = f.name().map_err(b)?.to_string();
        let yazi = [".xml", ".rels", ".jpg", ".jpeg", ".png", ".webp"].iter().any(|u| ad.to_lowercase().ends_with(u));
        let mut yeni = None;
        if yazi && f.is_file() {
            let mut v = Vec::new();
            (&mut f).take(SINIR + 1).read_to_end(&mut v).map_err(|_| Engel::Bozuk)?;
            if v.len() as u64 > SINIR {
                return Err(Engel::Buyuk);
            }
            if ad == "META-INF/manifest.xml" && v.windows(15).any(|p| p == b"encryption-data") {
                return Err(Engel::Parola);
            }
            yeni = parca(&ad, &v, z);
        }
        drop(f);
        let f = a.by_index_raw(i).map_err(b)?;
        let zaman = zip::DateTime::default();
        match yeni {
            Some(v) => {
                w.start_file(ad, SimpleFileOptions::default().compression_method(f.compression()).last_modified_time(zaman)).map_err(b)?;
                w.write_all(&v).map_err(|_| Engel::Bozuk)?;
            }
            None => w.raw_copy_file_touch(f, zaman, None).map_err(b)?,
        }
    }
    Ok(w.finish().map_err(b)?.into_inner())
}

/// PDF yazısını çözer: iki baytlı, UTF-8 ya da düz.
fn yazi(o: &Object) -> String {
    let Ok(b) = o.as_str() else { return String::new() };
    match b {
        [0xFE, 0xFF, k @ ..] => String::from_utf16_lossy(&k.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect::<Vec<_>>()),
        [0xEF, 0xBB, 0xBF, k @ ..] => String::from_utf8_lossy(k).into(),
        k => k.iter().map(|&c| c as char).collect(),
    }
}
const ISARET: &[&[u8]] = &[b"Text", b"FreeText", b"Highlight", b"Underline", b"StrikeOut", b"Squiggly", b"Ink", b"Popup", b"Square", b"Circle", b"Line", b"Stamp", b"Caret", b"FileAttachment", b"Polygon", b"PolyLine"];

/// Bir nesnenin içindeki bütün sözlükleri dolaşıp kişisel alanları çıkarır.
fn gez(o: &mut Object, derin: u32, z: &mut Izler, imza: &mut bool) {
    if derin > 40 {
        return;
    }
    match o {
        Object::Array(l) => l.iter_mut().for_each(|o| gez(o, derin + 1, z, imza)),
        Object::Dictionary(s) => sozluk(s, derin, z, imza),
        Object::Stream(a) => {
            sozluk(&mut a.dict, derin, z, imza);
            let jpg = match a.dict.get(b"Filter") {
                Ok(Object::Name(n)) => n == b"DCTDecode",
                Ok(Object::Array(l)) => l.len() == 1 && matches!(&l[0], Object::Name(n) if n == b"DCTDecode"),
                _ => false,
            };
            if jpg && a.content.starts_with(&[0xFF, 0xD8]) {
                // Görüntünün sonundaki dolgu baytları iz değildir; ayrı say.
                let mut ic = Izler::default();
                if let Ok(y) = foto::jpeg(&a.content, &mut ic) {
                    ic.0.retain(|i| i.ne != Ne::Ek);
                    if !ic.0.is_empty() {
                        a.set_content(y);
                        for i in ic.0 {
                            match i.deger {
                                crate::iz::Deger::Metin(m) => z.metin(i.ne, &m),
                                crate::iz::Deger::Konum(e, b) => z.konum(e, b),
                                crate::iz::Deger::Bayt(n) => z.bayt(i.ne, n as usize),
                                crate::iz::Deger::Sayi(n) => z.sayi(i.ne, n),
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
}
fn sozluk(s: &mut Dictionary, derin: u32, z: &mut Izler, imza: &mut bool) {
    *imza |= s.has(b"ByteRange");
    s.remove(b"Metadata");
    if s.remove(b"PieceInfo").is_some() {
        s.remove(b"LastModified");
    }
    if matches!(s.get(b"Subtype"), Ok(Object::Name(n)) if ISARET.contains(&n.as_slice())) && s.has(b"Rect") {
        if let Some(t) = s.remove(b"T") {
            z.metin(Ne::Kisi, &yazi(&t));
        }
        for t in [b"M".as_slice(), b"CreationDate"] {
            if let Some(t) = s.remove(t) {
                z.metin(Ne::Tarih, &yazi(&t));
            }
        }
    }
    for (_, o) in s.iter_mut() {
        gez(o, derin + 1, z, imza);
    }
}

pub fn pdf(d: &[u8], z: &mut Izler) -> Result<Vec<u8>, Engel> {
    let mut p = Document::load_mem(d).map_err(|_| if ara(d, b"/Encrypt") { Engel::Parola } else { Engel::Bozuk })?;
    if p.is_encrypted() || p.trailer.has(b"Encrypt") || ara(d, b"/Encrypt ") {
        return Err(Engel::Parola);
    }
    let sayfa = p.get_pages().len();
    if sayfa == 0 {
        return Err(Engel::Bozuk);
    }
    let bilgi = match p.trailer.remove(b"Info") {
        Some(Object::Reference(no)) => p.delete_object(no).and_then(|o| o.as_dict().cloned().ok()),
        Some(Object::Dictionary(s)) => Some(s),
        _ => None,
    };
    for (ad, o) in bilgi.iter().flat_map(|s| s.iter()) {
        let m = yazi(o);
        match ad.as_slice() {
            b"Author" => z.metin(Ne::Kisi, &m),
            b"Creator" | b"Producer" => z.metin(Ne::Program, &m),
            b"Title" => z.metin(Ne::Baslik, &m),
            b"Subject" | b"Keywords" => z.metin(Ne::Not, &m),
            b"CreationDate" | b"ModDate" | b"SourceModified" => z.metin(Ne::Tarih, &m),
            b"Company" => z.metin(Ne::Firma, &m),
            b"Trapped" => {}
            _ if !m.trim().is_empty() => z.metin(Ne::Not, &format!("{}: {m}", String::from_utf8_lossy(ad))),
            _ => {}
        }
    }
    let mut kayit = vec![];
    for (no, o) in &p.objects {
        if let Object::Stream(a) = o {
            if matches!(a.dict.get(b"Type"), Ok(Object::Name(n)) if n == b"Metadata") {
                foto::xmp(&a.decompressed_content().unwrap_or_else(|_| a.content.clone()), z);
                kayit.push(*no);
            }
        }
    }
    kayit.iter().for_each(|n| {
        p.objects.remove(n);
    });
    let mut imza = false;
    p.objects.values_mut().for_each(|o| gez(o, 0, z, &mut imza));
    if imza {
        return Err(Engel::Imza);
    }
    p.trailer.remove(b"ID");
    p.prune_objects();
    // Küçük biçimde yaz; okunup aynı sayıda sayfa çıkmazsa sade biçimde yaz.
    let mut c = Vec::with_capacity(d.len());
    let tamam = |c: &[u8]| Document::load_mem(c).is_ok_and(|y| y.get_pages().len() == sayfa);
    if p.clone().save_modern(&mut c).is_err() || !tamam(&c) {
        c.clear();
        p.save_to(&mut c).map_err(|_| Engel::Bozuk)?;
        if !tamam(&c) {
            return Err(Engel::Bozuk);
        }
    }
    Ok(c)
}
fn ara(d: &[u8], n: &[u8]) -> bool {
    d.windows(n.len()).any(|p| p == n)
}
