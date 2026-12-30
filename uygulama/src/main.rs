#![windows_subsystem = "windows"]
//! İz Silici: fotoğraf ve belgelerin içindeki konum, ad, cihaz ve tarih bilgisini gösterir ve siler.

mod belge;
mod foto;
mod iz;
#[cfg(test)]
mod sinama;
mod yer;

use corseus_ortak::{
    depo::{bitti, Depo, Is, Pay},
    dil::iki,
    dosya::{self, Neyi},
    egui::{self, pos2, vec2, Align, Align2, Id, Key, Layout, Rect, RichText, ScrollArea, Sense, Stroke, Ui, UiBuilder, WidgetInfo, WidgetType},
    ikif,
    kabuk::{self, Bilgi, Kabuk, Uygulama},
    resim::{self, Durum, Kucukler},
    tema::{self, ikon, kalin, yazi, Tur},
    ton,
};
use iz::{Engel, Iz, Izler};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering::Relaxed},
        Arc, Mutex,
    },
};

static BILGI: Bilgi = Bilgi {
    kimlik: "IzSilici",
    ad: ("İz Silici", "Trace Remover"),
    surum: env!("CARGO_PKG_VERSION"),
    simge: include_bytes!(concat!(env!("OUT_DIR"), "/simge64.rgba")),
    takim: [0xEFEFEB, 0xE4E4DE, 0xFFFFFF, 0xDADAD2, 0xC2C2B9, 0x151515, 0x55554E, 0xCF2617, 0xCF2617, 0xA51C10, 0x7D1208],
    boy: [1060.0, 720.0],
    en_az: [860.0, 580.0],
    tepsili: false,
    yazilar: &[("daktilo", "consola.ttf"), ("daktilok", "consolab.ttf")],
};

const UZANTI: &[&str] = &["jpg", "jpeg", "png", "webp", "heic", "heif", "avif", "docx", "docm", "xlsx", "xlsm", "pptx", "pptm", "odt", "ods", "odp", "pdf", "doc", "xls", "ppt"];
const SUZGEC: &str = "*.jpg;*.jpeg;*.png;*.webp;*.heic;*.heif;*.avif;*.docx;*.docm;*.xlsx;*.xlsm;*.pptx;*.pptm;*.odt;*.ods;*.odp;*.pdf";
const CIKTI: [&str; 2] = ["İzi silinenler", "Without traces"];
const EN_BUYUK: u64 = 1 << 30;

/// Fotoğrafsa bilgileri ayırır; değilse `None`.
pub fn ayikla_foto(d: &[u8], z: &mut Izler) -> Option<Result<Vec<u8>, Engel>> {
    if d.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some(foto::jpeg(d, z))
    } else if d.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(foto::png(d, z))
    } else if d.starts_with(b"RIFF") && d.get(8..12) == Some(b"WEBP") {
        Some(foto::webp(d, z))
    } else if d.get(4..8) == Some(b"ftyp") && matches!(d.get(8..12), Some(b"heic" | b"heix" | b"heim" | b"heis" | b"mif1" | b"msf1" | b"avif")) {
        Some(foto::heic(d, z))
    } else {
        None
    }
}
/// Dosyanın içindeki izler ve izsiz hâli. Tür, adına değil içine bakılarak anlaşılır.
fn ayikla(d: &[u8]) -> Result<(Vec<Iz>, Vec<u8>), Engel> {
    std::panic::catch_unwind(|| {
        let mut z = Izler::default();
        let c = match ayikla_foto(d, &mut z) {
            Some(c) => c?,
            None if d.starts_with(b"PK\x03\x04") => belge::ofis(d, &mut z)?,
            None if d[..d.len().min(1024)].windows(5).any(|p| p == b"%PDF-") => belge::pdf(d, &mut z)?,
            None if d.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) => return Err(Engel::Eski),
            None => return Err(Engel::Tanimadim),
        };
        Ok((z.bitir(), c))
    })
    .unwrap_or(Err(Engel::Bozuk))
}
fn ac(yol: &Path) -> Result<(Vec<Iz>, Vec<u8>), Engel> {
    if std::fs::metadata(yol).map_err(|_| Engel::Bozuk)?.len() > EN_BUYUK {
        return Err(Engel::Buyuk);
    }
    ayikla(&std::fs::read(yol).map_err(|_| Engel::Bozuk)?)
}

/// İzsiz dosyayı yazar; içinde iz kalmadığına bakmadan "oldu" demez.
fn temizle(kaynak: &Path, hedef: &Path) -> Result<(), String> {
    use std::io::Write;
    let (_, c) = ac(kaynak).map_err(|e| e.kisa().to_string())?;
    if ayikla(&c).map_or(true, |s| !s.0.is_empty()) {
        return Err(iki("tam silinemedi", "could not be fully cleaned").into());
    }
    let mut f = std::fs::File::create_new(hedef).map_err(|e| e.to_string())?;
    if let Err(e) = f.write_all(&c).and_then(|_| f.sync_all()) {
        drop(f);
        let _ = std::fs::remove_file(hedef);
        return Err(e.to_string());
    }
    Ok(())
}
/// Asılın yerine yazar; asıl Geri Dönüşüm Kutusu'na gider.
fn yerine(yol: &Path) -> Result<(), String> {
    let ara = dosya::benzersiz(&yol.with_file_name(format!("~{}", dosya::ad(yol))));
    temizle(yol, &ara)?;
    if !dosya::cope(&[yol.to_path_buf()]) || yol.exists() {
        let _ = std::fs::remove_file(&ara);
        return Err(iki("asıl dosya Geri Dönüşüm Kutusu'na konamadı", "the original could not go to the Recycle Bin").into());
    }
    std::fs::rename(&ara, yol).map_err(|e| e.to_string())
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
struct Ayar {
    yerine: bool,
}

struct Dosya {
    yol: PathBuf,
    boyut: u64,
    izler: Option<Result<Vec<Iz>, Engel>>,
    /// Silme sonucu: temiz dosyanın yeri ya da olmama nedeni.
    sonuc: Option<Result<PathBuf, String>>,
    /// Karartma çizgilerinin başladığı an.
    an: f64,
}
impl Dosya {
    fn iz(&self) -> usize {
        self.izler.as_ref().and_then(|i| i.as_ref().ok()).map_or(0, |i| i.len())
    }
    fn temiz(&self) -> bool {
        matches!(self.sonuc, Some(Ok(_)))
    }
    fn foto(&self) -> bool {
        matches!(dosya::uzanti(&self.yol).as_str(), "jpg" | "jpeg" | "png" | "webp" | "heic" | "heif" | "avif")
    }
}
type Kutu<T> = Arc<Mutex<Vec<(PathBuf, T)>>>;
struct Biten {
    dosya: usize,
    iz: usize,
    olmayan: usize,
    klasor: Option<PathBuf>,
}

struct Program {
    d: Depo<Ayar>,
    dosyalar: Vec<Dosya>,
    secili: usize,
    kaydir: bool,
    buyuk: Kucukler,
    secilen: Option<Is<Vec<PathBuf>>>,
    toplanan: Option<Is<Vec<(PathBuf, u64)>>>,
    bekleyen: Vec<PathBuf>,
    okunan: Kutu<Result<Vec<Iz>, Engel>>,
    okuma: Option<Is<()>>,
    silinen: Kutu<Result<PathBuf, String>>,
    silme: Option<Is<Option<PathBuf>>>,
    biten: Option<Biten>,
    geri: Vec<Dosya>,
}

fn main() {
    kabuk::calistir(&BILGI, |k| Program {
        d: Depo::ac(k.veri.join("secim.json")),
        dosyalar: vec![],
        secili: 0,
        kaydir: false,
        buyuk: Kucukler::yeni(&k.ctx, 24),
        secilen: None,
        toplanan: None,
        bekleyen: vec![],
        okunan: Default::default(),
        okuma: None,
        silinen: Default::default(),
        silme: None,
        biten: None,
        geri: vec![],
    });
}

/// İşi iki çekirdekte yürütür; her biten hemen ekrana gelir.
fn dagit<T: Send, G: Sync>(l: &[G], pay: &Pay, kutu: &Kutu<T>, ctx: &egui::Context, f: impl Fn(&G) -> (PathBuf, T) + Sync) {
    pay.toplam(l.len() as u64);
    let sira = AtomicUsize::new(0);
    std::thread::scope(|t| {
        for _ in 0..2.min(l.len()) {
            t.spawn(|| {
                while let Some(g) = l.get(sira.fetch_add(1, Relaxed)).filter(|_| !pay.durdu()) {
                    let s = f(g);
                    kutu.lock().unwrap().push(s);
                    pay.ekle(1);
                    ctx.request_repaint();
                }
            });
        }
    });
}

impl Program {
    fn mesgul(&self) -> bool {
        self.silme.is_some()
    }
    fn topla(&mut self, y: Vec<PathBuf>, k: &Kabuk) {
        self.bekleyen.extend(y);
        if self.toplanan.is_none() && !self.bekleyen.is_empty() && !self.mesgul() {
            let y = std::mem::take(&mut self.bekleyen);
            self.toplanan = Some(Is::basla(&k.ctx, move |_| {
                // Aynı klasör yeniden seçilince önceki temiz kopyalar listeye karışmasın.
                let cikti = |p: &Path| p.parent().and_then(|k| k.file_name()).is_some_and(|k| CIKTI.iter().any(|c| k.to_string_lossy().starts_with(c))) && !y.iter().any(|s| s == p || p.parent() == Some(s));
                dosya::topla(&y, UZANTI).into_iter().filter(|p| !cikti(p)).map(|p| (std::fs::metadata(&p).map_or(0, |m| m.len()), p)).map(|(b, p)| (p, b)).collect()
            }));
        }
    }
    fn oku(&mut self, k: &Kabuk) {
        let l: Vec<PathBuf> = self.dosyalar.iter().filter(|d| d.izler.is_none()).map(|d| d.yol.clone()).collect();
        if self.okuma.is_none() && !l.is_empty() {
            let (kutu, ctx) = (self.okunan.clone(), k.ctx.clone());
            self.okuma = Some(Is::basla(&k.ctx, move |p| dagit(&l, p, &kutu, &ctx, |y| (y.clone(), ac(y).map(|s| s.0)))));
        }
    }
    /// Silinecekler: yeni klasöre hepsi (paylaşmaya hazır), yerine yazarken yalnız izi olanlar.
    fn hedefler(&self) -> Vec<PathBuf> {
        let y = self.d.yerine;
        self.dosyalar.iter().filter(|d| matches!(&d.izler, Some(Ok(i)) if !y || !i.is_empty()) && !(y && d.temiz())).map(|d| d.yol.clone()).collect()
    }
    fn sil(&mut self, k: &Kabuk) {
        let l = self.hedefler();
        if l.is_empty() || self.silme.is_some() {
            return;
        }
        self.biten = None;
        for d in &mut self.dosyalar {
            d.sonuc = None;
        }
        self.silinen.lock().unwrap().clear();
        let (kutu, ctx, y) = (self.silinen.clone(), k.ctx.clone(), self.d.yerine);
        self.silme = Some(Is::basla(&k.ctx, move |p| {
            if y {
                dagit(&l, p, &kutu, &ctx, |d| (d.clone(), yerine(d).map(|_| d.clone())));
                return None;
            }
            let klasor = dosya::benzersiz(&l[0].parent().unwrap_or(Path::new("")).join(iki(CIKTI[0], CIKTI[1])));
            if let Err(e) = std::fs::create_dir_all(&klasor) {
                kutu.lock().unwrap().extend(l.iter().map(|d| (d.clone(), Err(e.to_string()))));
                return None;
            }
            // Aynı adlı dosyalar birbirinin üstüne yazmasın.
            let mut var = std::collections::HashSet::new();
            let l: Vec<(PathBuf, PathBuf)> = l
                .into_iter()
                .map(|d| {
                    let (g, u) = (d.file_stem().unwrap_or_default().to_string_lossy().to_string(), d.extension().map_or(String::new(), |u| format!(".{}", u.to_string_lossy())));
                    let ad = (1..).map(|i| if i == 1 { format!("{g}{u}") } else { format!("{g} ({i}){u}") }).find(|a| !var.contains(&a.to_lowercase())).unwrap();
                    var.insert(ad.to_lowercase());
                    let h = klasor.join(ad);
                    (d, h)
                })
                .collect();
            dagit(&l, p, &kutu, &ctx, |(d, h)| (d.clone(), temizle(d, h).map(|_| h.clone())));
            // Boş kaldıysa klasörü bırakma (dolu klasör zaten silinmez).
            std::fs::remove_dir(&klasor).is_err().then_some(klasor)
        }));
    }
    fn cikar(&mut self, i: usize) {
        if i < self.dosyalar.len() {
            self.dosyalar.remove(i);
            if self.secili > i || self.secili >= self.dosyalar.len() {
                self.secili = self.secili.saturating_sub(1);
            }
            self.biten = None;
        }
    }
    fn sec_dosya(&mut self, k: &Kabuk) {
        self.secilen = Some(k.sec(iki("Fotoğraf ve belge seç", "Choose photos and documents"), (iki("Fotoğraf ve belgeler", "Photos and documents"), SUZGEC), Neyi::Coklu));
    }
    fn sec_klasor(&mut self, k: &Kabuk) {
        self.secilen = Some(k.sec(iki("Klasör seç", "Choose a folder"), ("", ""), Neyi::Klasor));
    }

    fn liste(&mut self, ui: &mut Ui, k: &mut Kabuk, r: Rect) {
        ui.painter().rect_filled(r, 0.0, ton::yan());
        ui.painter().vline(r.right(), r.y_range(), Stroke::new(1.0_f32, ton::kenar()));
        let ic = r.shrink2(vec2(12.0, 12.0));
        let mesgul = self.mesgul();
        let n = self.dosyalar.len();
        ui.allocate_new_ui(UiBuilder::new().max_rect(Rect::from_min_max(pos2(ic.left(), ic.bottom() - 74.0), ic.max)), |ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
            ui.add_enabled_ui(!mesgul && self.secilen.is_none(), |ui| {
                ui.horizontal(|ui| {
                    let en = (ic.width() - 8.0) / 2.0;
                    if tema::dugme(ui, ikon::EKLE, iki("Dosya", "Files"), Tur::Yan, 34.0, en).clicked() {
                        self.sec_dosya(k);
                    }
                    if tema::dugme(ui, ikon::EKLE, iki("Klasör", "Folder"), Tur::Yan, 34.0, en).clicked() {
                        self.sec_klasor(k);
                    }
                });
            });
            ui.horizontal(|ui| {
                ui.spacing_mut().interact_size.y = 32.0;
                ui.label(RichText::new(if n == 1 { iki("1 dosya", "1 file").into() } else { ikif!("{n} dosya", "{n} files") }).font(kalin(14.0)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    k.ayar_dugmesi(ui, 32.0);
                    ui.add_enabled_ui(!mesgul, |ui| {
                        if tema::dugme(ui, "", iki("Boşalt", "Clear"), Tur::Sade, 32.0, 0.0).clicked() {
                            self.geri = std::mem::take(&mut self.dosyalar);
                            self.secili = 0;
                            self.biten = None;
                            k.soyle_dugme(iki("Liste boşaldı. Dosyaların yerinde duruyor.", "List cleared. Your files are untouched."), iki("Geri al", "Undo"), 1);
                        }
                    });
                });
            });
        });
        ui.allocate_new_ui(UiBuilder::new().max_rect(Rect::from_min_max(ic.min, pos2(ic.right(), ic.bottom() - 84.0))), |ui| {
            let n = self.dosyalar.len(); // Boşalt bu karede basılmış olabilir
            let boy = 50.0;
            let mut sil = None;
            ScrollArea::vertical().id_salt("liste").auto_shrink([false, false]).show_rows(ui, boy, n, |ui, ara| {
                ui.spacing_mut().item_spacing.y = 8.0;
                for i in ara {
                    let d = &self.dosyalar[i];
                    let (y, c) = ui.allocate_exact_size(vec2(ui.available_width() - 6.0, boy), Sense::click());
                    let ad = dosya::ad(&d.yol);
                    c.widget_info(|| WidgetInfo::selected(WidgetType::SelectableLabel, true, i == self.secili, &ad));
                    let sec = i == self.secili;
                    let p = ui.painter().with_clip_rect(y.intersect(ui.clip_rect()));
                    if sec || c.hovered() {
                        p.rect_filled(y, 4.0, if sec { ton::kart() } else { ton::kart2() });
                    }
                    if sec {
                        p.rect_filled(Rect::from_min_size(y.min, vec2(4.0, boy)), 0.0, ton::bakir());
                    }
                    let (m, renk) = match (&d.izler, &d.sonuc) {
                        (_, Some(Ok(_))) => (iki("izsiz", "clean").to_string(), ton::renk(0x1E6B3C)),
                        (_, Some(Err(_))) => (iki("silinemedi", "not cleaned").to_string(), ton::bakir()),
                        (None, _) => (iki("bakılıyor…", "checking…").to_string(), ton::sonuk()),
                        (Some(Err(e)), _) => (e.kisa().to_string(), ton::sonuk()),
                        (Some(Ok(l)), _) if l.is_empty() => (iki("iz yok", "no traces").to_string(), ton::renk(0x1E6B3C)),
                        (Some(Ok(l)), _) => {
                            let n = l.len();
                            (if n == 1 { iki("1 iz", "1 trace").into() } else { ikif!("{n} iz", "{n} traces") }, ton::bakir())
                        }
                    };
                    let mut is = egui::text::LayoutJob::simple_singleline(ad.clone(), kalin(14.0), ton::yazi());
                    is.wrap = egui::text::TextWrapping::truncate_at_width(y.width() - 40.0);
                    let g = p.layout_job(is);
                    p.galley(y.min + vec2(14.0, 6.0), g, ton::yazi());
                    p.text(y.min + vec2(14.0, 27.0), Align2::LEFT_TOP, m, yazi(13.5), ton::okunur(renk, if sec { ton::kart() } else { ton::yan() }, 4.5));
                    if c.clicked() {
                        self.secili = i;
                    }
                    if self.kaydir && sec {
                        ui.scroll_to_rect(y, None);
                        self.kaydir = false;
                    }
                    if !mesgul && ui.rect_contains_pointer(y) {
                        let q = Rect::from_center_size(pos2(y.right() - 16.0, y.top() + 15.0), vec2(22.0, 22.0));
                        let x = ui.interact(q, Id::new(("cikar", &d.yol)), Sense::click());
                        x.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, ikif!("Listeden çıkar: {ad}", "Remove from list: {ad}")));
                        ui.painter().text(q.center(), Align2::CENTER_CENTER, ikon::KAPAT, tema::simge_yazi(10.0), if x.hovered() { ton::bakir() } else { ton::sonuk() });
                        if x.clicked() {
                            sil = Some(i);
                        }
                    }
                    c.on_hover_text(d.yol.display().to_string());
                }
            });
            // Seçilen satır görünen alanın dışındaysa oraya kaydır.
            if std::mem::take(&mut self.kaydir) {
                let id = ui.make_persistent_id(Id::new("liste"));
                if let Some(mut s) = egui::scroll_area::State::load(ui.ctx(), id) {
                    s.offset.y = self.secili as f32 * (boy + 8.0);
                    s.store(ui.ctx(), id);
                    ui.ctx().request_repaint();
                }
            }
            if let Some(i) = sil {
                self.cikar(i);
            }
        });
    }

    /// Sağdaki kâğıt: dosyanın resmi, içindeki bilgiler, silinince üstlerinden geçen karartma.
    fn kagit(&mut self, ui: &mut Ui, r: Rect) {
        let Some(d) = self.dosyalar.get(self.secili) else { return };
        let foto = d.foto();
        let bas = match (&d.izler, d.temiz(), foto) {
            (_, true, _) if d.iz() > 0 => iki("İzler silindi", "Traces removed"),
            (None, ..) => iki("İçine bakılıyor…", "Looking inside…"),
            (Some(Err(_)), ..) => iki("Buna dokunmuyorum", "I'm leaving this one alone"),
            (Some(Ok(l)), _, true) if l.is_empty() => iki("Bu fotoğraf seni ele vermiyor", "This photo gives nothing away"),
            (Some(Ok(l)), _, false) if l.is_empty() => iki("Bu belge seni ele vermiyor", "This document gives nothing away"),
            (_, _, true) => iki("Bu fotoğraf neyi ele veriyor?", "What does this photo give away?"),
            _ => iki("Bu belge neyi ele veriyor?", "What does this document give away?"),
        };
        let ust = ui.allocate_new_ui(UiBuilder::new().max_rect(r), |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(RichText::new(bas).font(kalin(27.0)));
            ui.add(egui::Label::new(RichText::new(format!("{}   {}", dosya::ad(&d.yol), dosya::boyut(d.boyut))).font(yazi(14.5)).color(ton::sonuk())).truncate());
        });
        let r = Rect::from_min_max(pos2(r.left(), ust.response.rect.bottom() + 18.0), r.max);
        let resim = Rect::from_min_size(r.min, vec2((r.width() * 0.38).min(330.0), r.height()));
        // Resim ya da belge kâğıdı
        let uz = dosya::uzanti(&d.yol);
        let mut cizildi = false;
        if foto {
            match self.buyuk.al(ui.ctx(), &d.yol, 720) {
                Durum::Hazir(t) => {
                    let b = t.size_vec2();
                    let o = (resim.width() / b.x).min(resim.height() / b.y);
                    resim::ciz(ui.painter(), Rect::from_min_size(resim.min, b * o), t, false, 0.0);
                    cizildi = true;
                }
                Durum::Bekliyor => cizildi = true,
                Durum::Olmadi => {}
            }
        }
        if !cizildi {
            let k = Rect::from_min_size(resim.min, vec2(1.0, 1.36) * resim.width().min(resim.height() / 1.36));
            let p = ui.painter();
            p.rect(k, 0.0, ton::kart(), Stroke::new(1.0_f32, ton::kenar()));
            p.text(k.min + vec2(22.0, 20.0), Align2::LEFT_TOP, uz.to_uppercase(), kalin(30.0), ton::yazi());
            if !foto {
                for i in 0..((k.height() - 100.0) / 20.0).max(0.0) as usize {
                    let en = [0.95, 0.88, 0.98, 0.6, 0.0][i % 5];
                    p.rect_filled(Rect::from_min_size(k.min + vec2(22.0, 78.0 + i as f32 * 20.0), vec2((k.width() - 44.0) * en, 7.0)), 0.0, ton::kart2());
                }
            } else {
                p.text(k.min + vec2(22.0, 64.0), Align2::LEFT_TOP, iki("Resmi burada gösteremem", "I can't show this picture"), yazi(14.0), ton::sonuk());
            }
        }
        // Bilgiler
        let sag = Rect::from_min_max(pos2(resim.right() + 28.0, r.top()), r.max);
        ui.allocate_new_ui(UiBuilder::new().max_rect(sag), |ui| {
            let duz = |ui: &mut Ui, m: &str| {
                ui.add(egui::Label::new(RichText::new(m).font(yazi(16.0))).wrap());
            };
            if let Some(Err(e)) = &d.sonuc {
                duz(ui, &ikif!("Silinemedi: {e}. Asıl dosya olduğu gibi duruyor.", "Not cleaned: {e}. The original is untouched."));
                ui.add_space(12.0);
            }
            match &d.izler {
                None => {}
                Some(Err(e)) => duz(ui, e.uzun()),
                Some(Ok(l)) if l.is_empty() => duz(ui, iki("Konum, ad, cihaz ya da tarih bulmadım. İçindeki yazıya ya da resimde görünenlere bakmıyorum.", "I found no location, name, device or date. I don't check the text itself or what is visible in the picture.")),
                Some(Ok(l)) => {
                    let gecen = if d.temiz() { (ui.input(|i| i.time) - d.an) as f32 } else { -1.0 };
                    ScrollArea::vertical().id_salt(("izler", &d.yol)).auto_shrink([false, false]).show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 11.0;
                        let en = ui.available_width() - 10.0;
                        for (i, z) in l.iter().enumerate() {
                            let ad = ui.painter().layout(z.ne.ad().into(), tema::aile("daktilo", 15.5), ton::sonuk(), 104.0);
                            let deger = z.yaz();
                            let mut is = egui::text::LayoutJob::simple(deger.clone(), tema::aile("daktilok", 15.5), ton::yazi(), en - 112.0);
                            is.wrap.max_rows = 3;
                            let g = ui.painter().layout_job(is);
                            let (y, c) = ui.allocate_exact_size(vec2(en, g.size().y.max(ad.size().y)), Sense::hover());
                            let kapali = gecen >= 0.0;
                            c.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, format!("{}: {}", z.ne.ad(), if kapali { iki("silindi", "removed") } else { &deger })));
                            let p = ui.painter();
                            p.galley(y.min, ad, ton::sonuk());
                            let b = y.min + vec2(112.0, 0.0);
                            // Karartma satır satır soldan sağa çekilir.
                            let t = if kapali { tema::yumusak(((gecen - i as f32 * 0.07) / 0.35).clamp(0.0, 1.0)) } else { 0.0 };
                            if t < 1.0 {
                                p.galley(b, g.clone(), ton::yazi());
                                if kapali {
                                    ui.ctx().request_repaint();
                                }
                            }
                            if t > 0.0 {
                                for s in &g.rows {
                                    let k = s.rect.translate(b.to_vec2());
                                    p.rect_filled(Rect::from_min_size(k.min - vec2(3.0, 0.0), vec2((k.width() + 6.0) * t, k.height())), 0.0, ton::yazi());
                                }
                            }
                        }
                    });
                }
            }
        });
    }

    fn alt(&mut self, ui: &mut Ui, k: &mut Kabuk, r: Rect) {
        ui.painter().rect_filled(r, 0.0, ton::yan());
        ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0_f32, ton::kenar()));
        let ic = r.shrink2(vec2(24.0, 12.0));
        let sag = Rect::from_min_max(pos2(ic.right() - 240.0, ic.top()), ic.max);
        let sol = Rect::from_min_max(ic.min, pos2(sag.left() - 16.0, ic.bottom()));
        if let Some(i) = &self.silme {
            let (y, t) = (i.pay.yapilan.load(Relaxed), i.pay.toplam.load(Relaxed));
            ui.allocate_new_ui(UiBuilder::new().max_rect(sol), |ui| {
                ui.label(RichText::new(ikif!("{y} / {t} dosya hazır", "{y} of {t} files ready")).font(kalin(16.0)));
                ui.add_space(6.0);
                kabuk::ilerleme(ui, sol.width() - 8.0, i.pay.oran());
            });
            let durdu = i.pay.durdu();
            ui.allocate_new_ui(UiBuilder::new().max_rect(sag), |ui| {
                ui.add_enabled_ui(!durdu, |ui| {
                    if tema::dugme(ui, ikon::KAPAT, if durdu { iki("Duruyor…", "Stopping…") } else { iki("Durdur", "Stop") }, Tur::Yan, 46.0, 240.0).clicked() {
                        i.pay.dursun();
                    }
                });
            });
            return;
        }
        if let Some(b) = &self.biten {
            let (n, z, o) = (b.dosya, b.iz, b.olmayan);
            let ek = if o > 0 { ikif!(" · {o} dosya olmadı", " · {o} failed") } else { String::new() };
            let m = if n == 0 { iki("Hiçbir dosya temizlenemedi", "No file could be cleaned").to_string() } else { ikif!("{n} dosya izsiz{ek}", "Files without traces: {n}{ek}") };
            let a = if n == 0 {
                iki("Asıl dosyalar olduğu gibi duruyor.", "The originals are untouched.").to_string()
            } else if b.klasor.is_some() {
                ikif!("Silinen iz: {z}. Asıllar yerinde duruyor.", "Traces removed: {z}. The originals are untouched.")
            } else {
                ikif!("Silinen iz: {z}. Asıllar Geri Dönüşüm Kutusu'nda.", "Traces removed: {z}. The originals are in the Recycle Bin.")
            };
            ui.allocate_new_ui(UiBuilder::new().max_rect(sol), |ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.add(egui::Label::new(RichText::new(m).font(kalin(16.0))).truncate());
                ui.add(egui::Label::new(RichText::new(a).font(yazi(14.0)).color(ton::sonuk())).truncate());
            });
            let klasor = b.klasor.clone();
            ui.allocate_new_ui(UiBuilder::new().max_rect(sag), |ui| {
                if let Some(y) = klasor {
                    if tema::dugme(ui, "", iki("Klasörü aç", "Open folder"), Tur::Ana, 46.0, 240.0).clicked() {
                        dosya::ac(&y);
                    }
                } else if tema::dugme(ui, "", iki("Tamam", "OK"), Tur::Yan, 46.0, 240.0).clicked() {
                    self.biten = None;
                }
            });
            return;
        }
        ui.allocate_new_ui(UiBuilder::new().max_rect(sol), |ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            ui.horizontal(|ui| {
                for (y, m) in [(false, iki("Yeni klasöre", "Into a new folder")), (true, iki("Asılların yerine", "Replace originals"))] {
                    if kabuk::cip(ui, m, self.d.yerine == y, 28.0).clicked() && self.d.yerine != y {
                        self.d.yaz().yerine = y;
                    }
                }
            });
            let m = if self.d.yerine { iki("Asıllar Geri Dönüşüm Kutusu'na gider.", "The originals go to the Recycle Bin.") } else { iki("Asıllara dokunulmaz.", "The originals stay untouched.") };
            ui.add(egui::Label::new(RichText::new(m).font(yazi(13.5)).color(ton::sonuk())).truncate());
        });
        let n = self.hedefler().len();
        let okunuyor = self.okuma.is_some() || self.toplanan.is_some();
        ui.allocate_new_ui(UiBuilder::new().max_rect(sag), |ui| {
            let izli = self.dosyalar.iter().any(|d| d.iz() > 0);
            ui.add_enabled_ui(n > 0 && izli && !okunuyor, |ui| {
                let m = if okunuyor {
                    iki("Bakılıyor…", "Checking…").to_string()
                } else if !izli {
                    iki("Silinecek iz yok", "Nothing to remove").to_string()
                } else if n == 1 {
                    iki("İzleri sil", "Remove traces").to_string()
                } else {
                    ikif!("İzleri sil ({n} dosya)", "Remove traces ({n} files)")
                };
                if tema::dugme(ui, "", &m, Tur::Ana, 46.0, 240.0).clicked() {
                    if self.d.yerine {
                        k.sor(2, iki("Asılların yerine yazılsın mı?", "Replace the originals?"), if n == 1 { iki("Asıl dosya Geri Dönüşüm Kutusu'na gider; istersen oradan geri alırsın.", "The original goes to the Recycle Bin; you can restore it from there.").to_string() } else { ikif!("{n} asıl dosya Geri Dönüşüm Kutusu'na gider; istersen oradan geri alırsın.", "{n} originals go to the Recycle Bin; you can restore them from there.") }, iki("Yerine yaz", "Replace"));
                    } else {
                        self.sil(k);
                    }
                }
            });
        });
    }

    fn karsilama(&mut self, ui: &mut Ui, k: &mut Kabuk) {
        let r = ui.max_rect();
        ui.allocate_new_ui(UiBuilder::new().max_rect(Rect::from_min_size(pos2(r.right() - 60.0, r.top() + 12.0), vec2(44.0, 40.0))), |ui| k.ayar_dugmesi(ui, 36.0));
        // Sansürlü bir künye: programın ne yaptığını tek bakışta anlatır.
        let b = vec2(470.0, 196.0);
        let m = Rect::from_center_size(pos2(r.center().x, r.top() + r.height() * 0.33), b);
        let p = ui.painter();
        p.rect(m, 0.0, ton::kart(), Stroke::new(1.0_f32, ton::kenar()));
        let f = Rect::from_min_size(m.min + vec2(20.0, 20.0), vec2(124.0, 156.0));
        p.rect_filled(f, 0.0, ton::renk(0x86A9BD));
        let n = |x: f32, y: f32| f.min + f.size() * vec2(x, y);
        p.circle_filled(n(0.7, 0.25), 13.0, ton::renk(0xF7E3A1));
        p.add(egui::Shape::convex_polygon(vec![n(0.0, 1.0), n(0.0, 0.72), n(0.36, 0.45), n(1.0, 0.86), n(1.0, 1.0)], ton::renk(0x4A6B57), Stroke::NONE));
        for (i, (ad, en)) in [(iki("Konum", "Location"), 150.0), (iki("Kişi", "Person"), 110.0), (iki("Cihaz", "Device"), 172.0), (iki("Tarih", "Date"), 128.0)].iter().enumerate() {
            let y = m.top() + 24.0 + i as f32 * 40.0;
            p.text(pos2(f.right() + 22.0, y), Align2::LEFT_TOP, ad, tema::aile("daktilo", 15.5), ton::yazi());
            p.rect_filled(Rect::from_min_size(pos2(f.right() + 104.0, y - 2.0), vec2(*en, 22.0)), 0.0, ton::yazi());
        }
        let alt = Rect::from_min_max(pos2(r.left() + 40.0, m.bottom() + 28.0), pos2(r.right() - 40.0, r.bottom()));
        ui.allocate_new_ui(UiBuilder::new().max_rect(alt).layout(Layout::top_down(Align::Center)), |ui| {
            if self.toplanan.is_some() {
                ui.label(RichText::new(iki("Dosyalar bulunuyor…", "Finding the files…")).font(kalin(23.0)));
                return;
            }
            ui.label(RichText::new(iki("Fotoğraf ya da belgeni buraya bırak", "Drop your photos or documents here")).font(kalin(23.0)));
            ui.add_space(4.0);
            ui.label(RichText::new(iki("Göndermeden önce içinde saklı konumu, adını ve cihazını gör, sonra sil.", "See the hidden location, name and device before you share, then remove them.")).font(yazi(15.0)).color(ton::sonuk()));
            ui.add_space(20.0);
            ui.add_enabled_ui(self.secilen.is_none(), |ui| {
                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() - 390.0).max(0.0) / 2.0);
                    if tema::dugme(ui, ikon::EKLE, iki("Dosya seç", "Choose files"), Tur::Ana, 44.0, 190.0).clicked() {
                        self.sec_dosya(k);
                    }
                    ui.add_space(2.0);
                    if tema::dugme(ui, ikon::EKLE, iki("Klasör seç", "Choose a folder"), Tur::Yan, 44.0, 190.0).clicked() {
                        self.sec_klasor(k);
                    }
                });
            });
        });
    }
}

impl Uygulama for Program {
    fn her_kare(&mut self, k: &mut Kabuk) {
        self.d.tik(&k.ctx);
        if let Some(e) = self.d.hata.take() {
            k.soyle(ikif!("Kaydedilemedi: {e}", "Could not save: {e}"));
        }
        let mut y = k.birakilan();
        if let Some(s) = bitti(&mut self.secilen, &k.ctx) {
            y.extend(s);
        }
        self.topla(y, k);
        if let Some(g) = bitti(&mut self.toplanan, &k.ctx) {
            let bos = g.is_empty();
            let var: std::collections::HashSet<PathBuf> = self.dosyalar.iter().map(|d| d.yol.clone()).collect();
            let yeni: Vec<Dosya> = g.into_iter().filter(|g| !var.contains(&g.0)).map(|(yol, boyut)| Dosya { yol, boyut, izler: None, sonuc: None, an: 0.0 }).collect();
            if yeni.is_empty() {
                k.soyle(if bos { iki("Burada bakabildiğim bir fotoğraf ya da belge yok.", "No photo or document I can check here.") } else { iki("Bunlar zaten listede.", "These are already in the list.") });
            } else {
                self.dosyalar.extend(yeni);
                self.biten = None;
            }
        }
        for (y, s) in std::mem::take(&mut *self.okunan.lock().unwrap()) {
            if let Some(d) = self.dosyalar.iter_mut().find(|d| d.yol == y) {
                d.izler = Some(s);
            }
        }
        if bitti(&mut self.okuma, &k.ctx).is_some() || self.okuma.is_none() {
            self.oku(k);
        }
        let simdi = k.ctx.input(|i| i.time);
        for (y, s) in std::mem::take(&mut *self.silinen.lock().unwrap()) {
            if let Some(d) = self.dosyalar.iter_mut().find(|d| d.yol == y) {
                d.sonuc = Some(s);
                d.an = simdi;
            }
        }
        // Son dosyanın sonucu yukarıda işlendikten sonra toplamı yaz.
        if self.silme.as_ref().is_some_and(|i| i.pay.durdu()) {
            k.ctx.request_repaint();
        }
        let durdu = self.silme.as_ref().is_some_and(|i| i.pay.durdu());
        if let Some(klasor) = bitti(&mut self.silme, &k.ctx) {
            for (y, s) in std::mem::take(&mut *self.silinen.lock().unwrap()) {
                if let Some(d) = self.dosyalar.iter_mut().find(|d| d.yol == y) {
                    (d.sonuc, d.an) = (Some(s), simdi);
                }
            }
            if durdu {
                k.soyle(iki("Durduruldu. Bitenler hazır, kalanlara dokunulmadı.", "Stopped. Finished files are ready, the rest are untouched."));
            }
            let t = || self.dosyalar.iter().filter(|d| d.temiz());
            self.biten = Some(Biten { dosya: t().count(), iz: t().map(|d| d.iz()).sum(), olmayan: self.dosyalar.iter().filter(|d| matches!(d.sonuc, Some(Err(_)))).count(), klasor });
        }
        // Asılın yerine yazılanlar artık izsiz; sonuç kapanınca öyle görünsün.
        if self.biten.is_none() && self.silme.is_none() {
            for d in &mut self.dosyalar {
                if matches!(&d.sonuc, Some(Ok(y)) if *y == d.yol) {
                    (d.izler, d.sonuc) = (Some(Ok(vec![])), None);
                    d.boyut = std::fs::metadata(&d.yol).map_or(d.boyut, |m| m.len());
                }
            }
        }
        if k.cevap(1) {
            let mut g = std::mem::take(&mut self.geri);
            g.retain(|x| !self.dosyalar.iter().any(|d| d.yol == x.yol));
            self.dosyalar.splice(0..0, g);
        }
        if k.cevap(2) {
            self.sil(k);
        }
        if !self.mesgul() && !k.soru_acik() && k.ctx.memory(|m| m.focused().is_none()) {
            let (yuk, asa, sil) = k.ctx.input(|i| (i.key_pressed(Key::ArrowUp), i.key_pressed(Key::ArrowDown), i.key_pressed(Key::Delete)));
            if yuk && self.secili > 0 {
                self.secili -= 1;
                self.kaydir = true;
            }
            if asa && self.secili + 1 < self.dosyalar.len() {
                self.secili += 1;
                self.kaydir = true;
            }
            if sil {
                self.cikar(self.secili);
            }
        }
    }
    fn ciz(&mut self, ui: &mut Ui, k: &mut Kabuk) {
        if self.dosyalar.is_empty() {
            self.karsilama(ui, k);
            return;
        }
        let r = ui.max_rect();
        let liste = Rect::from_min_max(r.min, pos2(r.left() + 264.0, r.bottom()));
        let alt = Rect::from_min_max(pos2(liste.right(), r.bottom() - 72.0), r.max);
        self.liste(ui, k, liste);
        self.kagit(ui, Rect::from_min_max(pos2(liste.right() + 28.0, r.top() + 22.0), pos2(r.right() - 24.0, alt.top() - 16.0)));
        self.alt(ui, k, alt);
    }
    fn ayarlar(&mut self, ui: &mut Ui, _: &mut Kabuk) {
        kabuk::baslik(ui, iki("Neye dokunmaz?", "What stays?"));
        ui.label(RichText::new(iki("Görüntünün kendisi, belgedeki yazılar ve dosyanın adı aynı kalır. Fotoğraf yan dönmesin diye yön bilgisi de korunur.", "The picture itself, the text of a document and the file name stay the same. The orientation is also kept so photos don't turn sideways.")).font(yazi(14.0)).color(ton::sonuk()));
    }
    fn birak(&mut self) {
        for p in [self.silme.as_ref().map(|i| &i.pay), self.okuma.as_ref().map(|i| &i.pay)].into_iter().flatten() {
            p.dursun();
        }
        self.d.simdi();
    }
}
