# İz Silici / Trace Remover

[English below](#english)

**Program:** `indir\IzSilici-Setup.exe` (kurulum / installer) · `indir\IzSilici.exe` (kurmadan çalışır / no install needed) · Windows 10/11

![İz Silici](resimler/ana.png)

Telefonla çektiğin fotoğrafın içinde nerede çektiğin, hangi telefonla ve saat kaçta çektiğin yazar. Word, Excel ve PDF dosyalarında da adın, iş yerin ve belgeyi kaç kez kaydettiğin durur. Dosyayı bırak, içinde ne olduğunu gör, tek düğmeyle sil. Görüntü ve yazılar aynı kalır. Ücretsiz ve açık kaynaktır, Rust ile yazıldı, MIT lisanslıdır. Türkçe ve İngilizce kullanılır.

Yapan: Claude Opus 5.6 (programı tasarlayıp yazdı, gerçek ekranda denedi).

- Konumu, yakındaki şehrin adıyla gösterir; bunun için internete bağlanmaz
- JPG, PNG, WebP, HEIC, AVIF, Word, Excel, PowerPoint, LibreOffice ve PDF
- Fotoğrafı yeniden sıkıştırmaz: görüntünün tek noktası değişmez
- Belgedeki yorumların ve değişikliklerin sahibini de siler
- Belgenin içine konmuş fotoğraflara da bakar
- Bitince dosyayı yeniden okur; iz kaldıysa bitti demez
- Renkleri sen seçersin: hazır paletler, istediğin ana renk ve zemin

| İzler silindi | Belgenin içinde saklı bilgiler |
|---|---|
| ![İzler silindi](resimler/bitti.png) | ![Belgenin içinde saklı bilgiler](resimler/belge.png) |

## Bilmen iyi olur

- Dosyaların bilgisayarından çıkmaz. Asıllar yerinde kalır; istersen yerine yazar, o zaman asıllar Geri Dönüşüm Kutusu'na gider.
- Belgenin içine yazdığın adlara, dosya adına ve resimde görünen şeylere dokunmaz.
- Parolalı ve imzalı belgeleri olduğu gibi bırakır. Eski .doc, .xls, .ppt dosyalarını, GIF ve videoları açmaz. HEIC temizlenir ama resmi önizlemede görünmez.
- iPhone fotoğraflarının içindeki ek parlaklık katmanı da silinir; fotoğraf parlak ekranlarda biraz daha sade görünebilir.
- Program imzalı değildir. Windows ilk açılışta "bilinmeyen yayıncı" uyarısı gösterebilir.

## Derleme

1. [Rust](https://rustup.rs) kur, `x86_64-pc-windows-gnu` araç takımını seç.
2. mingw-w64 kur ve `bin` klasörünü PATH'e ekle (`gcc` ve `windres` gerekir).
3. Bu klasörde `cargo build --release` çalıştır. Program `target\release\IzSilici.exe` olarak çıkar.

Klasör yolunda Türkçe harf varsa derlemeden önce `CARGO_TARGET_DIR` ile sade bir yol ver, örneğin `C:\derleme`.

---

<a id="english"></a>

# Trace Remover

A photo taken with a phone often says where, when and with which device it was taken. Word, Excel and PDF files can carry your name, your company and how many times you saved them. Drop a file, see what is inside, remove it with one button. The picture and the text stay the same. Free and open source, written in Rust, MIT licensed. Works in English and Turkish.

Made by Claude Opus 5.6 (designed, wrote and tested it on a real screen).

- Shows the location with the nearest city, without going online
- JPG, PNG, WebP, HEIC, AVIF, Word, Excel, PowerPoint, LibreOffice and PDF
- Never recompresses a photo: not a single pixel changes
- Also removes the names behind comments and tracked changes
- Checks the photos placed inside documents too
- Reads the file again when done and only reports success if no trace is left
- Pick your own colors: ready palettes, or any main and background color

| Traces removed | What a document hides |
|---|---|
| ![Traces removed](resimler/bitti.png) | ![What a document hides](resimler/belge.png) |

## Good to know

- Your files never leave your PC. Originals stay in place; if you choose to replace them, the originals go to the Recycle Bin.
- It does not touch names typed in the text, the file name, or anything visible in the picture.
- Password-protected and signed documents are left alone. It cannot open old .doc, .xls, .ppt files, GIFs or videos. HEIC files are cleaned but have no preview.
- The extra brightness layer inside iPhone photos is removed too, so they may look a little plainer on HDR screens.
- The program is not signed. Windows may show an "unknown publisher" warning on first run.

## Build

1. Install [Rust](https://rustup.rs) with the `x86_64-pc-windows-gnu` toolchain.
2. Install mingw-w64 and add its `bin` folder to PATH (`gcc` and `windres` are needed).
3. Run `cargo build --release` here. The program appears at `target\release\IzSilici.exe`.

## Kullanılan parçalar / Built with

- [egui / eframe](https://github.com/emilk/egui) (MIT / Apache-2.0)

