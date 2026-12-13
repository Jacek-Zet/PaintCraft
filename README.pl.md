# PaintCraft — malarski silnik stylów

PaintCraft to aplikacja desktopowa typu "native", napisana w języku Rust z użyciem eframe/egui. Służy do artystycznego przemalowywania zdjęć algorytmicznymi pędzlami — bez chmury i bez modeli AI. Rendering jest w pełni lokalny i deterministyczny: ten sam obraz + ten sam preset daje ten sam wynik.

Nazwa nawiązuje do ArtCrafta: PaintCraft ma być otwartym, „rzemieślniczym” narzędziem do malarskich reinterpretacji grafiki.

## Uruchomienie

```powershell
cd C:\DAP
cargo run --release
```

**Zawsze używaj profilu `--release`.** Wersja debug jest kilkanaście razy wolniejsza (duża liczba pociągnięć pędzla na piksel). Gotowy plik to `target\release\paintcraft.exe`.

Po wczłaniu obrazu malowanie **startuje automatycznie**. Postęp widać w pasku u góry (etap + procent). „Zapisz wynik” dokańcza brakujące pociągnięcia przed zapisem, więc plik nigdy nie będzie tylko rozmytym podkładem.

Do trybu **Wideo** potrzebny jest **ffmpeg** (z `ffprobe`) dostępny w `PATH`. Najprościej zainstalować pełną wersję przez `winget install ffmpeg` lub rozpakować build „full” i dodać jego folder `bin` do `PATH`. Aplikacja nie pobiera ffmpeg sam.

## Licencja i autorzy

- **Autor / copyright:** VIDEOGRAF - Sławomir Zasadzki
- **Licencja:** MIT OR Apache-2.0 (zobacz `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`)
- **Status:** wczesna publiczna release, wersja 0.1.0

## Język

Interfejs i manual dostępni są w **językach angielskim i polskim**. Aplikacja wykrywa język systemowy przy pierwszym uruchomieniu i pamięta wybór użytkownika.

Preferencja języka jest przechowywana w:

- Windows: `%APPDATA%\PaintCraft\settings.json`
- inne systemy: `~/.config/paintcraft/settings.json`

Pliki presetów zachowują swoje kanoniczne polskie nazwy i metadane, więc istniejące pliki JSON pozostają kompatybilne. Angielska katalog jest warstwą wyświetlania; użytkownicze presetów wracają do swojej treści autorstwa.

## Funkcje

- **Studio** — wczytaj obraz, obserwuj czteroetapowy proces malowania, porównuj z oryginałem, nastaw styl na żywo i zapisz wynik.
- **Batch** — przemaluj listę obrazów lub cały folder tym samym stylem.
- **Keyframes** — przemaluj co N-klatkę sekwencji klatek do folderu `KEYFRAMES` obok źródeł, zachowując nazwy plików.
- **Video** — wyekstrahuj klipy za pomocą FFmpeg, przemaluj je tym samym stylem i zakoduj nowy MP4 z oryginalnym dźwiękiem.
- **Presets** — 46 wbudowanych stylów, edytowalne pliki JSON, import/export i live palette editor.
- **Bilingualny UI** — angielski/polski z pamiętzaniem wyboru języka.

## Controls

| Action | Krótka ścieżka / gest |
| --- | --- |
| Wczytaj obraz | **Przeglądaj obraz** lub przeciągnij plik na okno |
| Przybliż / oddal | **Scroll myszy** (ankerowany przy kursorze) |
| Przesuń widok | **przeciągnij przytrzymany przycisk lewy** |
| Dostosuj widok | **podwójne kliknięcie na kanwie** lub **Fit view** |
| Pokaż oryginał | **przytrzymaj SPACE** |
| Porównanie przed/po | **suwak Comparison** |
| Start / pauza / maluj ponownie | przycisk w pasku narzędzi |
| Zresetuj kanwię | **Reset canvas** |
| Zapisz zmiany presetu | **Ctrl+S** |

Po wczłaniu obrazu malowanie startuje automatycznie. Górny pasek pokazuje aktualny etap i postęp. **Zapisz wynik** kończy brakujące pociągnięcia przed zapisaniem pliku, więc wynik nigdy nie będzie tylko rozmytym podkładem.

## Katalog stylów

Katalog zawiera **46 wbudowanych presetów**, podzielonych na cztery dyscypliny. Lista jest filtrowana przez kategorię i wyszukiwana przez nazwę, epoche lub artystę w aktywnym języku.

**Painting (Malowanie):** Painterly Realism (domyślny), Watercolour, Gouache, Oil / Easel, Impressionism / Monet, Post-Impressionism / Van Gogh, Pointillism / Seurat, Expressionism / Munch, Fauvism / Matisse, Art Nouveau / Klimt, Ukiyo-e / Hokusai, Baroque / Caravaggio, Romanticism / Turner, Renaissance / Leonardo, Vermeer / Window Light, Surrealism / Dreamlike Precision, Pop Art / Ben-Day.

**Comics (Komiczek):** Ligne Claire Comic, Classic Comic Strip, Superhero Comic / Silver Age, Black-and-White Manga, Noir Comic / High Contrast, Underground / Counterculture, European Fantasy Comic, Vertical Digital Comic.

**Animation (Animacja):** Japanese Painted Animation, Classic Cel Animation, 1990s Anime, Flat TV / Television Animation, Soft 3D / Studio Animation, Mid-Century Modern / Animation, Claymation / Stop-Motion, 16-Bit Pixel Art.

**Cinema (Kino):** Film Noir, Neo-Noir, Three-Strip Colour / Classic Hollywood, Vintage / 1970s–80s, Western / Sepia, The Cabinet of Dr. Caligari, Metropolis, Early Trick Film / Theatre of Illusion, Cyberpunk Neon, Symmetrical Pastel / Auteur Cinema, Silent Cinema, Giallo, Cinematic Realism.

Presety kinowe nie służą tylko do „malowania innymi sliderami”: wykorzystują małe pędzlice, aby utrzymać czytelność detalu i budować charakter poprzez światłobłysk, paletę i symulację filmu. Independently settings kontrolują **highlight halation**, **grain**, **vignette** i **scratches/dust**. Techniczne preset różnią się też fizycznym nośnikiem: Watercolour mieszane wilgę i pokazuje papier, Gouache kładzię nieprzezroczyste plamy matowe, a Oil / Easel buduje warstwę impasto. 16-Bit Pixel Art dodaje finishing pass, który średni kwadratowe bloki; sulider **Pixelation** kontroluje go (0 wyłącza pass).

Opisy są pokazywane jako dymki podglądowe przy najechaniu myszką na wiersz stylu, aby lista pozostała zwięzła.

### Dostrajanie i palety

Lewy panel edytuje styl na żywo: kontrast, nasycenie, posterizacja, cień/nadmiar światła, globalny odcień koloru, paleta, rozmiar pędzla i długość pociągnięcia, krzywizna, flow alignment, przezroczystość, wilgotne mieszanie, kolorowe drgania, impasto, ink, struktura powierzchni, pixelation i efekty filmowe.

**Sekcja Colour palette** dodaje, usuwa i edytuje odcienie i określa, jak mocno piksele są przyciągane ku najbliższemu odcieniowi. Pusta paleta oznacza pełne kolory fotografii; siła 1.0 daje najspłaszczone, najautorowane kolory.

### Zapis presetów

- **Zapisz zmiany** (lub `Ctrl+S`) nadpisuje aktualny plik JSON presetów wartościami aktualnie pokazanymi na sliderach.
- **Zapisz jako nową…** tworzy oddzielny plik presetu i nigdy nie nadpisuje istniejącego.

Przycisk zapisu świeci, gdy styl ma niezatwierdzone zmiany. Nazewanie i zapisywanie tworzy nowy plik; stary preset zostaje na dysku.

Każdy preset to czytelny plik JSON w `presets/`. Można go edytować, kopiować i importować za pomocą **Import JSON**. Pełne esquema `PaintStyle` zachowuje się przy eksportie. Przy pierwszym uruchomieniu po aktualizacji brakujące wbudowane preset są automatycznie nasiane. Pliki usunięte lub edytowane nie są nadpisywane przy kolejnych startach.

### Przetwarzanie wsadowe

Karta **Batch** akceptuje listę obrazów lub cały folder. Cała seria używa **jednego stylu** — tego samego, który aktualnie pokazany jest w Studio. Jest to celowo prostsze niż wybieranie wielu stylów naraz: duży folder nie powinien uruchamiać tysięcy renderów.

Typowy workflow:

1. Dodaj folder lub obrazy do kolejki.
2. Kliknij **Tune on 1st image** — pierwszy plik otwiera się w Studio.
3. Dostraj styl za pomocą sliderów.
4. Wróć do Batch i kliknij **Start batch**.

Renderowanie odbywa się w ograniczonej puli równoległej (maksymalnie 8 obrazów jednocześnie), więc duży folder nie wyczerpuje pamięci ani nie blokuje interfejsu. Postęp raportowany na żywo, a anulowanie działa nawet w trakcie pojedynczego obrazu. Plik, który się nie udał, jest zapisany do logu i nie zatrzymuje pozostałych zadań.

**Sleep the computer after the batch** pozwala długiemu renderowi działać bez nadzoru. Po ostatnim pliku aplikacja czeka 5 sekund (z widocznym odliczaniem, które można anulować przez odznaczenie opcji) i następnie zawiesza system. Sen jest pomijany, jeśli batch został anulowany. Używa natywnego interfejsu Windows `SetSuspendState` bez dodatkowych narzędzi.

Domyślnie wyniki są zapisywane **obok zdjęć** w automatycznie utworzonym podfolderze (domyślnie `Przemalowane` / `Repainted`):

```text
selected_folder/
  photo_01.jpg
  photo_02.jpg
  Repainted/
    photo_01.png      ← nazwa pliku niezmieniona
    photo_02.png
```

Nazwa podfolderu jest edytowalna, można wybrać też **Custom folder**. Powtórzny render w ten sam folder nadpisuje pliki o tych samych nazwach; użyj innego podfolderu lub output folder, aby zachować wcześniejszy wynik.

### Keyframes z sekwencją klatek

Dla folderu klatki włącz **Keyframes (film sequence)** i ustaw przedział z suwą **Every Nth frame** (1–30). PaintCraft przemalowuje pierwszy klatkę i potem co N-ty klatkę (np. co 5: klatki 1, 6, 11, …) do nowego folderu `KEYFRAMES` obok źródeł. Nazwy plików pozostają bez zmian i używane jest naturalne sortowanie (`frame_2` przed `frame_10`):

```text
shot/
  0001.png
  0002.png
  0003.png
  …
  KEYFRAMES/
    0001.png
    0006.png
    0011.png
```

Ustawienie podfolder/custom-folder jest ignorowane w tym trybie. Jeśli kolejka zawiera pliki z kilku folderów, decyduje kolejność listy, która klatki są pobierane; aplikacja wyświetla wtedy ostrzeżenie.

### Wideo

Karta **Video** przemalowuje cały klip jednym stylem. Ścieżka jest lokalna i celowo prosta:

```text
clip → ffmpeg (PNG frames) → four-stage engine → ffmpeg (H.264 + AAC)
```

Workflow:

1. Wybierz **clip** (MP4, MOV, MKV, AVI, WEBM). Aplikacja czytrwa czas trwania, wymiary, source fps i obecność dźwięku.
2. Ustaw **style**, liczbę **output frames** (12/15/24/30 fps) i **max side** (640/960/1280/1920 px).
3. Kliknij **Tune on a sample frame** — reprezentatywna klatka otwiera się w Studio. Dostrajaj slider, wracaj do Video.
4. Kliknij **5 s preview**, sprawdź wynik, potem **Render full clip**. Pełny render jest zablokowany do momentu udanego previewa 5 s dla bieżących ustawień, fps, rozmiaru i stylu.

Wyniki są zapisywane obok źródła bez przepisywania nazwy klipu:

```text
clips/
  holiday.mp4
  holiday_paintcraft_podglad.mp4   ← pierwsze 5 s
  holiday_paintcraft.mp4           ← pełny klip
  holiday_paintcraft_klatki/       ← tylko z opcją „Keep frames”
```

Domyślne kodowanie to H.264 (`libx264`, CRF 18, `yuv420p`, `+faststart`) z AAC 192 kbps. Dźwięk jest zachowywany, gdy źródło ma go opcję włączoną. Tmp klatki są usuwane po zakodowaniu; **Keep frames for review** przenosi je do `<name>_paintcraft_klatki` (czyszczone przed każdym nowym renderem). Cały proces można anulować — aplikacja zatrzymuje aktualny proces FFmpeg lub partię malowania.

#### Ograniczenia wideo

Silnik jest deterministyczny dla danego stylu i rozmiaru, ale **nie śledzi ruchu między klatkami**. Statyczne obszary pozostają stabilne, a szybki ruch i drobny detal mogą powodować „wrzenie” pociągnięć, ponieważ kierunek pociągnięć zmienia się z klatki na klatkę. Jest to celowy element estetyki malowanego anime, a nie błąd; nie ma tutaj optycznego flow ani temporalnego wygładzania. Stąd:

- zaczynaj od **podglądu 5 s** przed renderem pełnego klipu;
- style graficzne z płaskimi polami koloru (comic, pixel art, noir, flat) są najbardziej stabilne;
- wszystkie klatki muszą mieć takie same wymiary; max side nie może zmieniać się w trakcie renderu, a źródło jest skalowane proporcjonalnie z parzystymi wymiarami i bez distortu SAR.

Tryb obsługuje jeden input i jeden output; nie obsługuje partii wielu klipsów ani edycji. Sekwencje PNG obsługuje karta **Batch**.

### Strukturacja projektu

```text
src/
  analysis/       gradients, structure tensor, colour grading
  brush/          brush masks, paths, paint mixing, impasto
  engine/         four painting stages + ink + texture + film
  presets/        PaintStyle schema, 46-style catalogue, JSON I/O
  i18n/           language switch and English catalogue metadata
  batch.rs        bounded parallel queue
  video.rs        video API: options, events, output paths
  video/          ffprobe, ffmpeg → painting → MP4 pipeline
  power.rs        native Windows sleep after a batch
  ui/             Studio, Batch, Video, canvas, sliders, theme
  settings.rs     persisted user preferences
  qa.rs           ignored preview-generating tests
presets/          style catalogue as JSON
preview/          sample renders (banner + catalogue)
docs/             detailed English and Polish manuals
```

### Testowanie

```powershell
cargo fmt
cargo check --release --tests
cargo test --release
```

Zignorowane testy QA generują obrazki-preview do `preview/`:

```powershell
cargo test --release qa_banner -- --ignored --nocapture
cargo test --release qa_catalog -- --ignored --nocapture
```

Test wideo end-to-end potrzebuje FFmpeg i można go uruchomić jako:

```powershell
cargo test --release qa_video_pipeline_end_to_end -- --ignored --nocapture
```

### Nazywanie i znaki handlowe

PaintCraft to projekt niezależny. Nie jest **powiązany z, nie jest wspierany przez, nie jest sponsoriowany przez, nie jest aprobowany przez** żaden studio, wydawca, artysta, zarząd lub właściciciel praw, których praca lub styl mógł inspirować preset.

Wbudowane preset używają opisowych nazw dla stylów, technik, ruchów i epok; aktywne nazwy firm/produktów i nazw żyjących artystów nie są używane jako nazwy preset. Historyczne artysty i public-domain ruchy mogą pojawiać się w deskryptywowo-educacyjny sposób. Zobacz `TRADEMARKS.md` i `INSPIRATIONS.md`.

Nie bundled żadnych logo stron trzecich, postaci, klatek filmowych lub innych chronionych dzieł. Licencje MIT i Apache-2.0 dotyczą kod źródłowy, definicje preset i dokumentacja autorstwa tego projektu. Nie udzielają praw do znaków towarowych ani postaci trzecich.

## Licencja i credity

Copyright (c) 2026 VIDEOGRAF - Sławomir Zasadzki.

Licensed under either of:

- Apache License, Version 2.0 (`LICENSE-APACHE`)
- MIT licence (`LICENSE-MIT`)

według wyboru. Nie zaznaczając inaczej, każda wkład_intencjonalnie_złożona na włączenie do tego projektu będzie dual-licensed powyżej, bez dodatkowych terminów.

Licencje zależności trzecoczęstotliwości są wymienione w `THIRD_PARTY_LICENSES.md`. FFmpeg jest zewnętrzną opcjonalną zależnością i nie jest dystrybuowany z tym projektem. Zobacz też `AUTHORS.md`, `CHANGELOG.md`, `CONTRIBUTING.md` i `CITATION.cff`.

Polska wersja tego dokumentu jest dostępna w `README.pl.md`. Szczegółowe manual: `docs/manual.en.md` i `docs/manual.pl.md`.