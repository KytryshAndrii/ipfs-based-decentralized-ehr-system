# Zrzuty ekranu do rozdziałów „Instrukcja wdrożeniowa” i „Instrukcja użytkownika”

Plik opisuje rysunki z katalogu `docs/screenshots/`. Dla każdego rysunku podano miejsce w pracy, powód umieszczenia i proponowany podpis.

## Warunki wykonania zrzutów

- data: 01.12.2026, kod z gałęzi `no-ucan` (stan przed commitem, interfejs zatwierdzony przez autora), programy w wersji *release* (`target/release`),
- system: Ubuntu 24.04 w WSL2 (WSLg), Rust 1.98.1, Cargo 1.98.1, zenity 4.0.1,
- dane wyłącznie syntetyczne: lekarz „dr Anna Malinowska”, pacjent „Jan Kowalski” (fikcyjny), pliki z archiwum `ehr-dane-testowe.zip` (folder `syntetyczne/`): `ekg_syntetyczne.png`, `opis_badania.txt`, `wynik_morfologii.json`; według README archiwum pliki syntetyczne można bez ograniczeń wstawiać na zrzuty ekranu w pracy,
- oba węzły działały na jednym komputerze: lekarz na porcie 4101, pacjent na porcie 4102, `EHR_PUBLIC_IP=127.0.0.1`,
- katalogi robocze: `tmp/ehr-shots/lekarz`, `tmp/ehr-shots/pacjent`, katalog domowy aplikacji `tmp/ehr-shots/home`, pliki przykładowe w `tmp/ehr-shots/home/dane-testowe` (folder `tmp/` jest w `.gitignore`).

Rysunki 1–3 z instrukcji wdrożeniowej przedstawiają tekst z terminala. Wyjście poleceń jest prawdziwe, ale obraz wygenerowano z tekstu narzędziem ImageMagick. Zamiast tych rysunków można wstawić te same polecenia jako listing (`lstlisting`). Listing jest czytelniejszy w druku i da się go skopiować.

## Instrukcja wdrożeniowa (`\chapter{Instrukcja wdrożeniowa}`)

Proponowana kolejność podrozdziałów: wymagania, kompilacja, konfiguracja, uruchomienie. Rysunki układają się w tej samej kolejności.

### deployment/01-toolchain-versions.png

- **Miejsce:** podrozdział „Wymagania”, po wymienieniu narzędzi.
- **Dlaczego:** pokazuje wersje narzędzi, na których zbudowano i przetestowano program. Zenity jest wymagane w Linuksie bez portalu XDG (np. WSL2): bez niego przycisk „Wybierz…” nie otwiera okna wyboru pliku.
- **Podpis:** „Wersje kompilatora Rust, menedżera Cargo i programu zenity w środowisku testowym”.
- **Odwołanie w tekście (przykład):** „Wersje narzędzi użytych do kompilacji przedstawiono na rys. X.”

### deployment/02-release-build.png

- **Miejsce:** podrozdział „Kompilacja”, po poleceniu `cargo build --release -p ehr-cli -p ehr-desktop`.
- **Dlaczego:** potwierdza, że jedno polecenie buduje obie aplikacje razem z bibliotekami `ipfs-*` i `ehr-*`. Kompilacja trwała 32 s, ponieważ zależności zewnętrzne były już skompilowane.
- **Podpis:** „Kompilacja aplikacji konsolowej i okienkowej w trybie *release*”.
- **Uwaga:** w ścieżkach widać katalog domowy autora (`/home/akytrysh/…`).

### deployment/03-release-binaries.png

- **Miejsce:** koniec podrozdziału „Kompilacja”.
- **Dlaczego:** pokazuje cztery pliki wykonywalne. Rola węzła (lekarz albo pacjent) jest ustalona przy kompilacji, dlatego każda aplikacja ma dwa pliki: `ehr-cli-doctor`, `ehr-cli-patient`, `ehr-desktop-doctor`, `ehr-desktop-patient`.
- **Podpis:** „Pliki wykonywalne aplikacji w katalogu *target/release*”.

### deployment/04-first-run-window.png

- **Miejsce:** podrozdział „Uruchomienie”, po poleceniu uruchamiającym `ehr-desktop-doctor`.
- **Dlaczego:** pierwsze uruchomienie nie wymaga plików konfiguracyjnych. Aplikacja sama otwiera formularz tworzenia profilu i kluczy.
- **Podpis:** „Okno pierwszego uruchomienia aplikacji lekarza”.

### deployment/05-data-directory.png

- **Miejsce:** podrozdział „Konfiguracja” albo „Uruchomienie”, przy opisie katalogu danych.
- **Dlaczego:** pokazuje, co program zapisuje na dysku po utworzeniu profilu: `profile.json`, klucze w `keys/` (`node-key.enc`, `pgp-public.asc`, `pgp-secret.asc`) oraz trzy bazy LevelDB (`contacts.leveldb`, `index.leveldb`, `ehr-blockstore.leveldb`). Katalog `ehr-doctor-data` albo `ehr-patient-data` powstaje w katalogu, z którego uruchomiono program. Aplikacja konsolowa i okienkowa jednej roli korzystają z tego samego katalogu, ale nie mogą działać jednocześnie.
- **Podpis:** „Katalog danych węzła lekarza po utworzeniu profilu”.

### deployment/06-cli-node-start.png

- **Miejsce:** podrozdział „Konfiguracja”, przy zmiennych środowiskowych.
- **Dlaczego:** pokazuje działanie zmiennej `EHR_LISTEN_PORT` (port 4101) i hasła przekazanego przez `EHR_PASSWORD` (wartość zamaskowano na rysunku). Lekarz zawsze działa w trybie DHT Server (`[DHT] LAN Server`). Wiersze `LISTEN` podają adres, pod którym węzeł przyjmuje połączenia. Sześć wierszy `DHT_PROVIDING_STARTED` (bloki trzech udostępnionych dokumentów i ich manifestów) zastąpiono znakiem […].
- **Podpis:** „Uruchomienie węzła lekarza w aplikacji konsolowej”.
- **Do opisania w tekście:** `EHR_LISTEN_PORT` (port TCP, domyślnie 4101), `EHR_PUBLIC_IP` (adres w zaproszeniu, domyślnie adres interfejsu z trasą domyślną), `EHR_PASSWORD` (hasło bez pytania w terminalu, tylko CLI).

## Instrukcja użytkownika (`\chapter{Instrukcja użytkownika}`)

Rysunki prowadzą przez podstawowy przypadek użycia: lekarz udostępnia wynik badania, a pacjent go odczytuje. Kroki: utworzenie profili, zaproszenie, akceptacja kontaktu, dodanie dokumentu, odbiór i podgląd u pacjenta. Rozdział nie może składać się z samych rysunków, dlatego każdy krok wymaga 2–4 zdań opisu.

### Krok 1. Utworzenie profilu lekarza

**user-guide/01-doctor-create-profile.png**
- **Miejsce:** początek rozdziału.
- **Dlaczego:** pokazuje wypełniony formularz: imię i nazwisko oraz hasło wpisane dwa razy. Hasło chroni klucze, a jego utrata uniemożliwia ich odzyskanie (informację trzeba podać w tekście, okno jej nie wyświetla). Hasło musi mieć co najmniej 8 znaków.
- **Podpis:** „Tworzenie profilu lekarza przy pierwszym uruchomieniu”.

**user-guide/02-doctor-main-empty.png**
- **Miejsce:** zaraz po rys. 01.
- **Dlaczego:** główne okno lekarza bez pacjentów. Widać przycisk „+” przy liście „Pacjenci”, od którego zaczyna się zapraszanie.
- **Podpis:** „Główne okno aplikacji lekarza przed dodaniem pacjentów”.

### Krok 2. Zaproszenie pacjenta

**user-guide/03-doctor-invite.png**
- **Miejsce:** opis zapraszania pacjenta.
- **Dlaczego:** pokazuje jednorazowe zaproszenie `ehr1:…`, ważne 1 godzinę. Lekarz przekazuje ten tekst pacjentowi.
- **Podpis:** „Jednorazowe zaproszenie pacjenta”.

**user-guide/04-patient-main-empty.png**
- **Miejsce:** początek opisu aplikacji pacjenta. Profil pacjenta tworzy się tak samo jak profil lekarza (rys. 01), więc formularza nie powtórzono.
- **Dlaczego:** okno pacjenta ma kategorie dokumentów i listę „Lekarze” z przyciskiem „+”.
- **Podpis:** „Główne okno aplikacji pacjenta przed dodaniem lekarza”.

**user-guide/05-patient-connect-doctor.png**
- **Miejsce:** po rys. 04.
- **Dlaczego:** pacjent wkleja zaproszenie w oknie „Dodaj lekarza” i wybiera „Połącz”.
- **Podpis:** „Wklejenie zaproszenia od lekarza w aplikacji pacjenta”.
- **Uwaga:** w środowisku WSLg schowek między oknami nie działał przy automatycznym sterowaniu. Wklejony kod pochodzi z polecenia `ehr-cli-doctor invite` na tym samym profilu lekarza. Ma ten sam format i działa tak samo jak kod z rys. 03, ale jest inny.

**user-guide/06-patient-doctor-added.png**
- **Miejsce:** po rys. 05.
- **Dlaczego:** lekarz pojawia się na liście „Lekarze”. Pasek stanu informuje, że dokumenty pojawią się po akceptacji kontaktu przez lekarza.
- **Podpis:** „Lekarz dodany do kontaktów pacjenta”.

### Krok 3. Akceptacja kontaktu przez lekarza

**user-guide/07-doctor-contact-request.png**
- **Miejsce:** opis akceptacji.
- **Dlaczego:** prośba pacjenta pojawia się sama w sekcji „Prośby o kontakt” z oznaczeniem „nowy”. Lista odświeża się co 3 s.
- **Podpis:** „Prośba o kontakt od pacjenta w aplikacji lekarza”.

**user-guide/08-doctor-accept-dialog.png**
- **Miejsce:** po rys. 07.
- **Dlaczego:** lekarz sprawdza dokument tożsamości pacjenta i może poprawić imię i nazwisko przed akceptacją. Pod nazwiskiem widać identyfikator DID pacjenta.
- **Podpis:** „Okno akceptacji prośby o kontakt”.

**user-guide/09-doctor-patient-accepted.png**
- **Miejsce:** po rys. 08.
- **Dlaczego:** pacjent przechodzi do listy „Pacjenci”. Od tej chwili lekarz może mu udostępniać dokumenty.
- **Podpis:** „Pacjent na liście pacjentów lekarza po akceptacji”.

### Krok 4. Udostępnienie dokumentu

**user-guide/10-doctor-file-chooser.png**
- **Miejsce:** opis dodawania dokumentu, po wybraniu pacjenta i przycisku „Dodaj dokument”.
- **Dlaczego:** przycisk „Wybierz…” otwiera systemowe okno wyboru pliku, więc ścieżki nie trzeba wpisywać ręcznie. Okno pokazuje folder z plikami przykładowymi (obraz EKG, opis badania, wynik morfologii w FHIR JSON, nagranie i wideo).
- **Podpis:** „Systemowe okno wyboru pliku”.
- **Uwaga:** okno pochodzi z programu zenity. Napisy są po angielsku, ponieważ system testowy miał angielskie ustawienia regionalne. W systemie z polskimi ustawieniami okno ma polskie napisy.

**user-guide/11-doctor-add-document.png**
- **Miejsce:** po rys. 10.
- **Dlaczego:** po wyborze pliku program uzupełnia ścieżkę i nazwę widoczną dla pacjenta. Lekarz wybiera kategorię i odbiorcę z listy pacjentów (domyślnie pacjent zaznaczony po lewej). Pole „Dostęp ważny do” program wylicza sam: data wystawienia plus 20 lat, w UTC. Ta data trafia do podpisanego manifestu FHIR jako prawo odczytu.
- **Podpis:** „Formularz udostępnienia dokumentu pacjentowi”.

**user-guide/12-doctor-documents-issued.png**
- **Miejsce:** po rys. 11.
- **Dlaczego:** lista dokumentów pacjenta u lekarza po udostępnieniu trzech plików: obrazu EKG, opisu badania i wyniku morfologii (FHIR JSON). Nagłówek podaje liczbę dokumentów i datę ostatniej zmiany.
- **Podpis:** „Dokumenty udostępnione pacjentowi”.

**user-guide/13-doctor-preview.png**
- **Miejsce:** po rys. 12. Rysunek opcjonalny.
- **Dlaczego:** panel szczegółów pokazuje podgląd obrazu, autora, wersję, termin ważności i stan „zaszyfrowany, podpis zweryfikowany”. Przy każdym dokumencie lekarz ma akcje „Podgląd”, „Pobierz” i „Edytuj” (nowa wersja).
- **Podpis:** „Podgląd dokumentu w aplikacji lekarza”.

### Krok 5. Odbiór i podgląd dokumentu przez pacjenta

**user-guide/14-patient-login.png**
- **Miejsce:** początek opisu odbioru.
- **Dlaczego:** przy kolejnym uruchomieniu aplikacja prosi tylko o hasło. Imię i nazwisko odczytuje z profilu.
- **Podpis:** „Logowanie pacjenta przy kolejnym uruchomieniu”.

**user-guide/15-patient-documents.png**
- **Miejsce:** po rys. 14.
- **Dlaczego:** lista dokumentów pacjenta z nazwą lekarza, rozmiarem i datą. Pacjent ma tylko akcje „Podgląd” i „Pobierz”, bez „Edytuj”. Węzeł pacjenta sam sprawdził skrzynkę zaraz po zalogowaniu i odebrał trzy dokumenty (w dzienniku `[INBOX] SYNCED new=3`); później sprawdza ją co 30 s.
- **Podpis:** „Dokumenty pacjenta odebrane od lekarza”.

**user-guide/16-patient-preview-download.png**
- **Miejsce:** koniec rozdziału, jako zaobserwowany wynik przypadku użycia.
- **Dlaczego:** pacjent widzi odszyfrowany obraz EKG i stan „zaszyfrowany, podpis zweryfikowany”. Po wyborze „Pobierz” pasek stanu podaje ścieżkę zapisanego pliku. Pobrany plik jest identyczny z oryginałem (sprawdzono poleceniem *cmp*).
- **Podpis:** „Podgląd i pobranie dokumentu przez pacjenta”.

**user-guide/17-patient-preview-text.png**
- **Miejsce:** po rys. 16. Rysunek opcjonalny.
- **Dlaczego:** podgląd dokumentu tekstowego `opis_badania.txt`: aplikacja pokazuje odszyfrowaną treść bezpośrednio w panelu szczegółów. Termin „Ważny do 01.12.2046 (UTC)” pochodzi z podpisanego manifestu.
- **Podpis:** „Podgląd dokumentu tekstowego w aplikacji pacjenta”.

## Wstawianie rysunku w LaTeX

Tytuł rysunku jest pod rysunkiem, a odwołanie w tekście przez numer.

```latex
\begin{figure}[htbp]
  \centering
  \includegraphics[width=\textwidth]{screenshots/user-guide/11-doctor-add-document.png}
  \caption{Formularz udostępnienia dokumentu pacjentowi}
  \label{fig:ui-dodanie-dokumentu}
\end{figure}
```

Przykładowe zdanie: „Formularz udostępnienia dokumentu przedstawiono na rys.~\ref{fig:ui-dodanie-dokumentu}.”
