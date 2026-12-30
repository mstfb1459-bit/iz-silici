//! Örnek dosyalarla sınama. `IZ_ORNEK` klasörü verilirse oradaki dosyaların temizini `cikti` içine yazar.

use crate::{ayikla, foto, iz::*, yer};

#[test]
fn sehir() {
    assert_eq!(yer::yakin(41.33, 36.27).unwrap().0, "Samsun");
    assert!(yer::yakin(0.0, -30.0).is_none());
}

#[test]
fn bozuk_dosya_kapatmaz() {
    for bas in [&b"\xFF\xD8\xFF\xE1\xFF\xFFExif\0\0II*\0\xFF\xFF\xFF\x7F"[..], b"\x89PNG\r\n\x1a\n\xFF\xFF\xFF\xFFeXIf", b"RIFF\xFF\xFF\xFF\xFFWEBPEXIF\xFF\xFF\xFF\xFF", b"\0\0\0\x10ftypheic\0\0\0\0\0\0\0\x09meta\0", b"PK\x03\x04bozuk", b"%PDF-1.7 bozuk", b"", b"\xD0\xCF\x11\xE0"] {
        assert!(ayikla(bas).is_err());
    }
    // Rastgele bozulmuş EXIF
    let mut e = b"II*\0\x08\0\0\0\x03\0".to_vec();
    e.extend((0..400u32).map(|i| (i * 7919 % 251) as u8));
    for i in 0..e.len() {
        let mut k = e.clone();
        k[i] = 0xFF;
        foto::exif(&k, &mut Izler::default());
        foto::exif(&k[..i], &mut Izler::default());
    }
}

#[test]
fn xml_yazisi() {
    assert_eq!(foto::coz("A&amp;B &#252;&#xFC; &lt;"), "A&B üü <");
    let mut z = Izler::default();
    foto::xmp(br#"<x photoshop:City="Atakum" exif:GPSLatitude="41,19.8N" exif:GPSLongitude="36,16.2E"><dc:creator><rdf:Seq><rdf:li>Deniz Y</rdf:li></rdf:Seq></dc:creator></x>"#, &mut z);
    let l = z.bitir();
    assert!(l.iter().any(|i| i.deger == Deger::Metin("Deniz Y".into())));
    assert!(l.iter().any(|i| matches!(i.deger, Deger::Konum(a, b) if (a - 41.33).abs() < 0.001 && (b - 36.27).abs() < 0.001)));
}

#[test]
fn ornekler() {
    let Some(k) = std::env::var_os("IZ_ORNEK").map(std::path::PathBuf::from) else { return };
    let _ = std::fs::create_dir_all(k.join("cikti"));
    for d in std::fs::read_dir(&k).unwrap().flatten().filter(|d| d.path().is_file()) {
        let ad = d.file_name().to_string_lossy().to_string();
        match ayikla(&std::fs::read(d.path()).unwrap()) {
            Err(e) => println!("== {ad}: {e:?}"),
            Ok((l, c)) => {
                println!("== {ad}");
                l.iter().for_each(|i| println!("   {:10} {}", i.ne.ad(), i.yaz()));
                let kalan = ayikla(&c).unwrap().0;
                std::fs::write(k.join("cikti").join(&ad), &c).unwrap();
                assert!(kalan.is_empty(), "{ad}: {kalan:?}");
            }
        }
    }
}
