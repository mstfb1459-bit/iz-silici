; İz Silici kurulum programı: ISCC /DKaynak=<release klasörü> kurulum.iss
#define Ad "İz Silici"
#define Kimlik "A07F5797-1FB8-5B78-8430-CAD6E4132970"
#define Exe "IzSilici.exe"
#ifndef Kaynak
  #define Kaynak SourcePath + "..\target\release"
#endif
#define Surum GetStringFileInfo(Kaynak + "\" + Exe, "ProductVersion")
#define Site "https://github.com/mstfb1459-bit/iz-silici"
#ifndef Cikti
  #define Cikti SourcePath + "..\indir"
#endif
#define CiktiAdi "IzSilici-Setup"
#define Simge SourcePath + "logo.ico"
#define Resim SourcePath + "logo.png"
#define YanResim SourcePath + "yan.png"
#define Kilit "Local\Corseus.IzSilici"
#define Veri "{localappdata}\Corseus\IzSilici"

#include "sablon.iss"

[Files]
Source: "{#Kaynak}\{#Exe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
