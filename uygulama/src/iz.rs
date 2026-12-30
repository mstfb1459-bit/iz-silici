//! Dosyanın içinde bulunan bilgiler ve ekranda nasıl yazıldıkları.

use crate::yer;
use corseus_ortak::{
    dil::{iki, ingilizce},
    dosya, ikif,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ne {
    Konum,
    Kisi,
    Firma,
    Yol,
    Cihaz,
    Seri,
    Tarih,
    Sure,
    Kayit,
    Baslik,
    Not,
    Program,
    Cekim,
    Duzenleme,
    Onizleme,
    Gizli,
    Ek,
}
impl Ne {
    pub fn ad(self) -> &'static str {
        match self {
            Ne::Konum => iki("Konum", "Location"),
            Ne::Kisi => iki("Kişi", "Person"),
            Ne::Firma => iki("İş yeri", "Company"),
            Ne::Yol => iki("Klasör", "Folder"),
            Ne::Cihaz => iki("Cihaz", "Device"),
            Ne::Seri => iki("Seri no", "Serial no"),
            Ne::Tarih => iki("Tarih", "Date"),
            Ne::Sure => iki("Çalışma", "Edit time"),
            Ne::Kayit => iki("Kayıt", "Saves"),
            Ne::Baslik => iki("Başlık", "Title"),
            Ne::Not => iki("Not", "Note"),
            Ne::Program => iki("Program", "Software"),
            Ne::Cekim => iki("Çekim", "Capture"),
            Ne::Duzenleme => iki("Geçmiş", "History"),
            Ne::Onizleme => iki("Önizleme", "Preview"),
            Ne::Gizli => iki("Gizli", "Hidden"),
            Ne::Ek => iki("Ek veri", "Extra"),
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Deger {
    Metin(String),
    Konum(f64, f64),
    Bayt(u64),
    Sayi(u64),
}
#[derive(Clone, PartialEq, Debug)]
pub struct Iz {
    pub ne: Ne,
    pub deger: Deger,
}

/// Bulunanların listesi: aynı bilgi bir kez yazılır, boyutlar toplanır.
#[derive(Default, Debug)]
pub struct Izler(pub Vec<Iz>);
impl Izler {
    pub fn metin(&mut self, ne: Ne, m: &str) {
        let m: String = m.trim_matches(|c: char| c.is_whitespace() || c == '\0').chars().map(|c| if c.is_control() { ' ' } else { c }).take(300).collect();
        let m = if ne == Ne::Tarih { tarih(&m) } else { m };
        if !m.is_empty() {
            self.koy(ne, Deger::Metin(m));
        }
    }
    pub fn bayt(&mut self, ne: Ne, b: usize) {
        self.topla(ne, b as u64, true);
    }
    pub fn sayi(&mut self, ne: Ne, n: u64) {
        self.topla(ne, n, false);
    }
    pub fn konum(&mut self, en: f64, boy: f64) {
        if en.abs() <= 90.0 && boy.abs() <= 180.0 && (en, boy) != (0.0, 0.0) {
            // Aynı yer iki ayrı kayıtta küçük farkla durur; bir kez göster.
            if !self.0.iter().any(|i| matches!(i.deger, Deger::Konum(a, b) if (a - en).abs() < 0.001 && (b - boy).abs() < 0.001)) {
                self.koy(Ne::Konum, Deger::Konum(en, boy));
            }
        }
    }
    fn topla(&mut self, ne: Ne, n: u64, bayt: bool) {
        if n == 0 {
            return;
        }
        for i in &mut self.0 {
            if i.ne == ne {
                if let Deger::Bayt(x) | Deger::Sayi(x) = &mut i.deger {
                    *x += n;
                    return;
                }
            }
        }
        self.koy(ne, if bayt { Deger::Bayt(n) } else { Deger::Sayi(n) });
    }
    fn koy(&mut self, ne: Ne, deger: Deger) {
        let i = Iz { ne, deger };
        if !self.0.contains(&i) {
            self.0.push(i);
        }
    }
    /// En özel bilgi en üstte.
    pub fn bitir(mut self) -> Vec<Iz> {
        self.0.sort_by_key(|i| i.ne as u8);
        self.0
    }
}

/// Dosyalardaki değişik tarih yazılışlarını "yyyyaaggssdd" rakamlarına indirir; anlamazsa aynen bırakır.
fn tarih(m: &str) -> String {
    let r: String = m.chars().filter(|c| c.is_ascii_digit()).take(12).collect();
    let s = |a: usize, b: usize| r.get(a..b).and_then(|x| x.parse::<u32>().ok()).unwrap_or(0);
    if r.starts_with("0000") {
        return String::new();
    }
    if r.len() >= 8 && (1900..2200).contains(&s(0, 4)) && (1..=12).contains(&s(4, 6)) && (1..=31).contains(&s(6, 8)) {
        return if r.len() == 12 { r } else { r[..8].into() };
    }
    m.into()
}
fn tarih_yaz(r: &str) -> String {
    if !(r.len() == 8 || r.len() == 12) || !r.bytes().all(|c| c.is_ascii_digit()) {
        return r.into();
    }
    let (y, a, g) = (&r[..4], &r[4..6], &r[6..8]);
    let mut m = if ingilizce() { format!("{y}-{a}-{g}") } else { format!("{g}.{a}.{y}") };
    if r.len() == 12 {
        m += &format!(" {}:{}", &r[8..10], &r[10..12]);
    }
    m
}

impl Iz {
    pub fn yaz(&self) -> String {
        match &self.deger {
            Deger::Metin(m) if self.ne == Ne::Tarih => tarih_yaz(m),
            Deger::Metin(m) => m.clone(),
            Deger::Konum(e, b) => {
                let k = format!("{e:.5}, {b:.5}");
                match yer::yakin(*e, *b) {
                    Some((y, km)) if km < 40 => ikif!("{y} yakınları\n{k}", "near {y}\n{k}"),
                    Some((y, km)) => ikif!("{y} çevresi, {km} km  ({k})", "{km} km from {y}  ({k})"),
                    None => k,
                }
            }
            Deger::Bayt(n) => {
                let b = dosya::boyut(*n);
                match self.ne {
                    Ne::Onizleme => ikif!("içinde ayrı bir küçük resim, {b}", "a separate small picture, {b}"),
                    Ne::Duzenleme => ikif!("düzenleme kaydı, {b}", "editing record, {b}"),
                    Ne::Ek => ikif!("dosyanın arkasına eklenmiş, {b}", "added after the file's end, {b}"),
                    _ => ikif!("cihazın kendi notları, {b}", "private notes by the device, {b}"),
                }
            }
            Deger::Sayi(n) => match self.ne {
                Ne::Sure => {
                    let (s, d) = (n / 60, n % 60);
                    if s > 0 {
                        ikif!("üzerinde {s} saat {d} dakika çalışılmış", "worked on for {s} h {d} min")
                    } else {
                        ikif!("üzerinde {d} dakika çalışılmış", "worked on for {d} min")
                    }
                }
                Ne::Kayit if *n == 1 => iki("1 kez kaydedilmiş", "saved once").into(),
                Ne::Kayit => ikif!("{n} kez kaydedilmiş", "saved {n} times"),
                _ => ikif!("ışık, odak ve benzeri {n} bilgi", "{n} details such as exposure and focus"),
            },
        }
    }
}

/// Dosyaya neden dokunulmadığı.
#[derive(Clone, PartialEq, Debug)]
pub enum Engel {
    Parola,
    Imza,
    Eski,
    Tanimadim,
    Bozuk,
    Buyuk,
}
impl Engel {
    pub fn kisa(&self) -> &'static str {
        match self {
            Engel::Parola => iki("parolalı", "password protected"),
            Engel::Imza => iki("imzalı", "signed"),
            Engel::Eski => iki("eski biçim", "old format"),
            Engel::Tanimadim => iki("tanınmadı", "not recognised"),
            Engel::Bozuk => iki("okunamadı", "unreadable"),
            Engel::Buyuk => iki("çok büyük", "too large"),
        }
    }
    pub fn uzun(&self) -> &'static str {
        match self {
            Engel::Parola => iki("Bu belge parolalı. İçini göremediğim için dokunmuyorum.", "This document has a password. I can't see inside, so I leave it alone."),
            Engel::Imza => iki("Bu belge elektronik imzalı. İzleri silmek imzayı bozar, o yüzden dokunmuyorum.", "This document is digitally signed. Removing traces would break the signature, so I leave it alone."),
            Engel::Eski => iki("Eski Office dosyası (doc, xls, ppt) ya da parolalı belge. Word'de yeni biçimde kaydedip tekrar dene.", "An old Office file (doc, xls, ppt) or a protected one. Save it in the new format and try again."),
            Engel::Tanimadim => iki("Bu dosyanın türünü tanımıyorum.", "I don't recognise this file type."),
            Engel::Bozuk => iki("Bu dosya bozuk ya da okunamıyor.", "This file is damaged or can't be read."),
            Engel::Buyuk => iki("Bu dosya 1 GB'tan büyük, açamıyorum.", "This file is over 1 GB, I can't open it."),
        }
    }
}
