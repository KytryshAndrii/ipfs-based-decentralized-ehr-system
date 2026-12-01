# GPG – szyfrowanie, podpis i role w zdecentralizowanym systemie EHR opartym na IPFS

## 1. Cel dokumentu

Celem dokumentu jest analiza mechanizmu kryptograficznego GPG (GNU Privacy Guard).

Analiza dotyczy możliwości wykorzystania tej technologii w demonstracyjnym systemie elektronicznej dokumentacji medycznej (EHR), opartym na protokole IPFS (InterPlanetary File System).

Głównym problemem projektowym jest rozdzielenie uprawnień pomiędzy pacjentem a placówką medyczną lub lekarzem, bez konieczności stosowania centralnego serwera autoryzacji.

System powinien zapewniać:

1. Niezależne działanie węzłów IPFS pacjentów i placówek medycznych.
2. Możliwość zapisywania i pobierania dokumentów medycznych.
3. Poufność dokumentacji medycznej.
4. Uniemożliwienie pacjentowi odczytania dokumentów innego pacjenta.
5. Możliwość identyfikacji podmiotu wystawiającego dokument medyczny.
6. Rozdzielenie uprawnień do tworzenia i odczytywania dokumentacji.
7. Brak centralnego serwera odpowiadającego za przechowywanie dokumentów i autoryzację użytkowników.

---

## 2. Założenia architektury EHR

W projektowanym rozwiązaniu każdy uczestnik sieci posiada własny węzeł IPFS.

### 2.1. Pacjent

Pacjent posiada:

- własny węzeł IPFS,
- aplikację umożliwiającą zarządzanie dokumentami medycznymi,
- własną parę kluczy kryptograficznych,
- możliwość pobierania dokumentów przeznaczonych dla niego,
- możliwość udostępniania dokumentów innym uprawnionym podmiotom.

### 2.2. Placówka medyczna / lekarz

Placówka medyczna posiada:

- własny węzeł IPFS,
- aplikację umożliwiającą wystawianie dokumentów medycznych,
- własną parę kluczy kryptograficznych,
- możliwość podpisywania dokumentów,
- możliwość szyfrowania dokumentów dla wybranych pacjentów,
- możliwość pobierania dokumentów, do których posiada odpowiedni dostęp.

### 2.3. Komunikacja

Komunikacja między uczestnikami odbywa się przy wykorzystaniu IPFS.

Przykładowa topologia:

```text
              SIEĆ IPFS (P2P)
                     |
         +-----------+-----------+
         |           |           |
     Pacjent A   Pacjent B   Placówka L
         |           |           |
      IPFS A       IPFS B      IPFS L
         |           |           |
      Klucze A     Klucze B    Klucze L
```

Ważne: brak centralnego serwera nie oznacza braku zasad zaufania. System nadal musi określać, które klucze publiczne należą do pacjentów, lekarzy i placówek.

---

# 3. GPG – GNU Privacy Guard

## 3.1. Czym jest GPG?

GPG (GNU Privacy Guard) jest narzędziem implementującym standard OpenPGP.

Umożliwia:

- szyfrowanie plików,
- odszyfrowywanie plików,
- generowanie kluczy kryptograficznych,
- podpisywanie danych,
- weryfikowanie podpisów cyfrowych.

GPG wykorzystuje kryptografię asymetryczną oraz szyfrowanie hybrydowe.

Każdy uczestnik posiada parę kluczy:

- klucz publiczny,
- klucz prywatny.

Klucz publiczny może być udostępniany innym uczestnikom.

Klucz prywatny powinien pozostawać pod wyłączną kontrolą właściciela.

## 3.2. Mechanizm szyfrowania

GPG wykorzystuje szyfrowanie hybrydowe.

W uproszczeniu:

1. Generowany jest losowy klucz symetryczny.
2. Dokument jest szyfrowany kluczem symetrycznym.
3. Klucz symetryczny jest zabezpieczany dla wskazanych odbiorców z wykorzystaniem ich kluczy publicznych.
4. Powstaje zaszyfrowany plik.
5. Uprawniony odbiorca wykorzystuje swój klucz prywatny do odzyskania klucza symetrycznego.
6. Odbiorca odszyfrowuje dokument.

Dzięki temu jeden dokument może zostać zaszyfrowany dla wielu odbiorców.

## 3.3. Przykład zastosowania GPG w EHR

Placówka medyczna przygotowuje dokument pacjenta A.

Dokument powinien być czytelny dla:

- pacjenta A,
- uprawnionego lekarza L.

Dokument nie powinien być czytelny dla pacjenta B.

Przebieg:

```text
               Placówka medyczna
                       |
                       v
               Wynik_badania.pdf
                       |
                       v
                  GPG Encrypt
                       |
             +---------+---------+
             |                   |
       Klucz publiczny     Klucz publiczny
         pacjenta A          lekarza L
             |                   |
             +---------+---------+
                       |
                       v
              Wynik_badania.gpg
                       |
                       v
                   IPFS Add
                       |
                       v
                       CID
                       |
            +----------+----------+
            |          |          |
        Pacjent A   Pacjent B   Lekarz L
            |          |          |
        Pobiera      Pobiera     Pobiera
            |          |          |
        Odszyfruje    Odmowa    Odszyfruje
```

Pacjent B może pobrać zaszyfrowany plik, jeśli jest on dostępny w IPFS i zna odpowiedni CID.

Nie może jednak odszyfrować dokumentu bez klucza prywatnego jednego z uprawnionych odbiorców lub uzyskania dostępu do równoważnego materiału kryptograficznego.

## 3.4. Integracja GPG z IPFS

GPG działa niezależnie od protokołu IPFS.

Nie wymaga modyfikowania samego IPFS.

Szyfrowanie odbywa się przed dodaniem dokumentu do sieci.

### Krok 1. Szyfrowanie dokumentu

```bash
gpg --encrypt \
  --recipient pacjent_A \
  --recipient lekarz_L \
  --output wynik.pdf.gpg \
  wynik.pdf
```

Identyfikatory odbiorców muszą odpowiadać wcześniej zaimportowanym i poprawnie zweryfikowanym kluczom publicznym.

### Krok 2. Dodanie dokumentu do IPFS

```bash
ipfs add wynik.pdf.gpg
```

Przykładowy wynik:

```text
added bafy... wynik.pdf.gpg
```

Zwrócony CID identyfikuje zaszyfrowany plik.

### Krok 3. Pobranie dokumentu

```bash
ipfs get <CID> -o wynik.pdf.gpg
```

### Krok 4. Odszyfrowanie dokumentu

```bash
gpg --decrypt \
  --output wynik.pdf \
  wynik.pdf.gpg
```

Jeżeli użytkownik nie posiada odpowiedniego klucza prywatnego, odszyfrowanie zakończy się niepowodzeniem.

## 3.5. Podpisy cyfrowe GPG

GPG umożliwia również podpisywanie dokumentów.

Podpis cyfrowy pozwala wykryć zmianę podpisanych danych i zweryfikować, że podpis został utworzony kluczem odpowiadającym określonemu kluczowi publicznemu.

Przykład:

```bash
gpg --detach-sign \
  --output wynik.pdf.sig \
  wynik.pdf
```

Weryfikacja:

```bash
gpg --verify wynik.pdf.sig wynik.pdf
```

W systemie EHR podpisy mogą służyć do rozróżnienia:

- dokumentu wystawionego przez zaufanego lekarza,
- dokumentu dodanego przez pacjenta,
- dokumentu zmodyfikowanego po podpisaniu.

Ważne:

Poprawny podpis cyfrowy nie oznacza automatycznie, że podpisujący jest lekarzem.

System musi posiadać mechanizm wiarygodnego powiązania klucza publicznego z tożsamością i rolą osoby podpisującej.

Może to być lokalnie zarządzany rejestr zaufanych kluczy placówek i lekarzy lub inny mechanizm ustanawiania zaufania.

## 3.6. Zalety GPG

1. **Poufność dokumentów**

   Nieuprawniony uczestnik nie może odczytać poprawnie zaszyfrowanego dokumentu bez odpowiedniego klucza.

2. **Brak konieczności centralizacji**

   Szyfrowanie i odszyfrowywanie mogą odbywać się lokalnie.

3. **Prosta integracja z IPFS**

   Do IPFS trafia zaszyfrowany plik.

4. **Obsługa wielu odbiorców**

   Jeden dokument można zaszyfrować dla pacjenta i lekarza.

5. **Podpisy cyfrowe**

   Możliwa jest weryfikacja integralności i kryptograficznego pochodzenia dokumentów.

6. **Dojrzała technologia**

   GPG posiada rozbudowaną dokumentację i narzędzia.

7. **Możliwość wykorzystania w demonstracyjnym prototypie**

   Podstawową funkcjonalność można sprawdzić przy pomocy interfejsu CLI.

## 3.7. Wady GPG

1. Nie jest kompletnym systemem autoryzacji.
2. Nie definiuje bezpośrednio ról pacjenta i lekarza.
3. Wymaga zarządzania kluczami kryptograficznymi.
4. Utrata klucza prywatnego może uniemożliwić odzyskanie dokumentów.
5. Udostępnienie dokumentu nowemu odbiorcy wymaga operacji na kluczach lub ponownego przygotowania zaszyfrowanych danych.
6. Cofnięcie uprawnienia nie usuwa wcześniej pobranych lub odszyfrowanych kopii.
7. Podpis cyfrowy samodzielnie nie potwierdza uprawnień zawodowych lekarza.
8. Użytkownik może mieć trudności z bezpiecznym zarządzaniem kluczami.

## 3.8. Główne ograniczenie GPG

GPG odpowiada na pytanie:

> Czy użytkownik posiada odpowiedni klucz umożliwiający odszyfrowanie dokumentu?

Nie odpowiada samodzielnie na pytania:

> Czy użytkownik jest lekarzem?

> Czy lekarz może wystawić dokument dla określonego pacjenta?

> Czy pacjent może zmienić oficjalną historię dokumentacji medycznej?

Takie reguły muszą zostać zaimplementowane w warstwie aplikacji.

---

# 4. Problem rozdzielenia ról pacjenta i placówki

W projekcie zakłada się dwie podstawowe role:

1. Pacjent.
2. Placówka medyczna / lekarz.

Role te powinny posiadać różne uprawnienia.

## 4.1. Proponowana macierz uprawnień

| Operacja | Pacjent | Placówka / lekarz |
|---|---|---|
| Odczyt własnej dokumentacji | Tak | Zależnie od uprawnień |
| Odczyt cudzej dokumentacji | Nie | Tylko z odpowiednim dostępem |
| Dodanie własnego pliku | Tak | Tak |
| Wystawienie oficjalnego dokumentu medycznego | Nie | Tak |
| Podpisanie dokumentu własnym kluczem | Tak | Tak |
| Uznanie podpisu za podpis uprawnionego lekarza | Nie automatycznie | Po weryfikacji roli |
| Udostępnienie własnych dokumentów | Tak, zgodnie z modelem kluczy | Zgodnie z przyjętymi zasadami |
| Odszyfrowanie dokumentacji innego pacjenta | Nie | Tylko jeśli posiada odpowiedni dostęp |

Istotne jest rozróżnienie pomiędzy:

- możliwością technicznego dodania pliku do IPFS,
- możliwością uznania pliku za autentyczny dokument medyczny.

Każdy użytkownik może dodać dowolny plik do własnego węzła IPFS.

System EHR nie musi jednak traktować takiego pliku jako oficjalnego dokumentu medycznego.

Oficjalny dokument powinien posiadać możliwy do zweryfikowania podpis uprawnionego wystawcy.

## 4.2. Jak zapobiec podszywaniu się pacjenta pod lekarza?

Proponowany mechanizm:

1. Placówka lub lekarz posiada własną parę kluczy.
2. System EHR posiada informację, które klucze należą do zaufanych wystawców.
3. Dokument medyczny jest podpisywany kluczem prywatnym lekarza.
4. Aplikacja pacjenta weryfikuje podpis.
5. Dokument jest oznaczany jako dokument medyczny wystawiony przez uprawniony podmiot tylko wtedy, gdy podpis i uprawnienie wystawcy zostaną poprawnie zweryfikowane.

Bez centralnego serwera nadal trzeba zdefiniować zasady ustanawiania i aktualizowania zaufania do kluczy.

---

# 5. Rozważane warianty architektury

## 5.1. Wariant IPFS + GPG

Architektura:

```text
Placówka medyczna
        |
        v
Utworzenie dokumentu
        |
        v
Podpis cyfrowy lekarza
        |
        v
Szyfrowanie GPG
        |
        v
Zapis do IPFS
        |
        v
        CID
        |
        v
Pacjent pobiera szyfrogram
        |
        v
Odszyfrowanie kluczem prywatnym
        |
        v
Weryfikacja podpisu dokumentu
```

### Zalety

- zapewnienie poufności dokumentów,
- prosta integracja z istniejącym IPFS,
- możliwość szyfrowania dla wielu odbiorców,
- możliwość weryfikacji podpisów dokumentów,
- brak konieczności centralnego serwera.

### Wady

- konieczność opracowania własnej logiki ról,
- problem dystrybucji i weryfikacji kluczy,
- ograniczone możliwości cofania dostępu,
- brak natywnego delegowania szczegółowych uprawnień.

### Ocena

Wariant odpowiedni do pierwszej demonstracyjnej implementacji, której podstawowym wymaganiem jest zapewnienie poufności plików medycznych.

---

# 6. Rekomendowane rozwiązanie

Na obecnym etapie projektu rekomendowany jest wariant:

## IPFS + GPG + lokalna weryfikacja ról i podpisów

Uzasadnienie:

1. Podstawowym wymaganiem jest ochrona dokumentacji przed odczytem przez nieuprawnionych pacjentów.
2. GPG bezpośrednio realizuje wymaganie poufności.
3. IPFS pozostaje odpowiedzialny za rozproszone przechowywanie i wymianę zaszyfrowanych plików.
4. Podpisy cyfrowe mogą służyć do weryfikacji wystawcy dokumentu.
5. Lokalna logika aplikacji może rozróżniać dokumenty pacjenta od dokumentów wystawionych przez placówkę.
6. Implementacja nie wymaga pełnego systemu delegowania uprawnień.
7. Rozwiązanie jest zgodne z demonstracyjnym charakterem pracy dyplomowej.

## 6.1. Zakres bezpieczeństwa proponowanego MVP

Implementacja powinna zapewniać:

- generowanie lub import par kluczy GPG,
- weryfikację kluczy publicznych uczestników,
- szyfrowanie dokumentów przed zapisem do IPFS,
- dodawanie szyfrogramów do IPFS,
- pobieranie plików na podstawie CID,
- odszyfrowywanie dokumentów przez uprawnionych odbiorców,
- podpisywanie dokumentów przez wystawcę,
- weryfikację podpisów,
- rozróżnienie roli pacjenta i placówki na poziomie aplikacji.

Nie zakłada się implementacji pełnej infrastruktury zarządzania tożsamością i uprawnieniami.

---

# 7. Proponowane scenariusze testowe

| ID | Scenariusz | Oczekiwany rezultat |
|---|---|---|
| T01 | Placówka szyfruje dokument dla pacjenta A | Powstaje poprawny szyfrogram |
| T02 | Placówka dodaje szyfrogram do IPFS | IPFS zwraca CID |
| T03 | Pacjent A pobiera dokument z IPFS | Plik zostaje pobrany |
| T04 | Pacjent A odszyfrowuje dokument | Odszyfrowanie kończy się powodzeniem |
| T05 | Pacjent B pobiera szyfrogram pacjenta A | Pobranie może się udać |
| T06 | Pacjent B próbuje odszyfrować dokument pacjenta A | Odszyfrowanie kończy się niepowodzeniem |
| T07 | Lekarz podpisuje dokument, a pacjent weryfikuje podpis | Podpis zostaje poprawnie zweryfikowany |
| T08 | Pacjent próbuje przedstawić własny podpis jako podpis lekarza | Aplikacja nie uznaje dokumentu za wystawiony przez zaufanego lekarza |
| T09 | Zaszyfrowany dokument zostaje zmodyfikowany | Zmiana CID lub błąd weryfikacji integralności wykrywa modyfikację |
| T10 | Dokument jest pobierany z drugiego węzła IPFS | Transfer pomiędzy niezależnymi węzłami przebiega poprawnie |

Testy powinny wykorzystywać syntetyczne dane medyczne.

---

# 8. Ograniczenia proponowanego rozwiązania

## 8.1. Cofnięcie dostępu

Jeśli lekarz uzyskał dostęp do dokumentu, odszyfrował go i zapisał kopię, późniejsze cofnięcie uprawnienia nie usuwa tej kopii.

Dotyczy to każdej architektury opartej na szyfrowaniu.

Dostęp do przyszłych wersji dokumentów można ograniczyć poprzez zastosowanie nowych kluczy i odpowiednie ponowne szyfrowanie.

## 8.2. Utrata klucza prywatnego

Utrata klucza prywatnego może uniemożliwić odszyfrowanie dokumentacji, jeśli nie istnieje odpowiedni mechanizm odzyskiwania dostępu.

System powinien przewidywać przynajmniej procedurę tworzenia bezpiecznej kopii zapasowej kluczy na potrzeby demonstracji.

## 8.3. Zarządzanie zaufaniem

System musi wiedzieć, które klucze publiczne reprezentują uprawnione placówki i lekarzy.

Możliwe podejścia obejmują:

- lokalną listę zaufanych kluczy,
- ręczną weryfikację kluczy,
- podpisywanie kluczy przez zaufane podmioty,
- dodatkowy zdecentralizowany mechanizm potwierdzania tożsamości.

Wybór konkretnego mechanizmu wymaga odrębnej decyzji architektonicznej.

## 8.4. Dostępność dokumentów

IPFS nie gwarantuje stałego przechowywania dokumentów.

Węzły odpowiedzialne za utrzymywanie dokumentacji powinny stosować mechanizm pinning lub inną strategię replikacji.

## 8.5. Prywatność metadanych

Szyfrowanie pliku chroni jego zawartość, ale niekoniecznie wszystkie metadane związane z jego przechowywaniem, identyfikatorami i wymianą w sieci IPFS.

Nie należy publikować w jawnej postaci:

- imion i nazwisk pacjentów,
- numerów PESEL,
- rozpoznań medycznych,
- identyfikatorów pozwalających bezpośrednio powiązać dokument z konkretną osobą.

W demonstracyjnym prototypie należy wykorzystywać dane fikcyjne.

## 8.6. Integralność i autentyczność

CID umożliwia identyfikowanie zawartości.

Nie potwierdza jednak samodzielnie, że dany dokument został wystawiony przez uprawnionego lekarza.

Do potwierdzania kryptograficznego pochodzenia dokumentów należy wykorzystać podpisy cyfrowe i wiarygodne powiązanie kluczy z rolami uczestników.

---

# 9. Otwarte decyzje architektoniczne

Przed implementacją wymagają ustalenia następujące kwestie.

### D01. Zarządzanie kluczami

- Czy aplikacja będzie generowała klucze GPG?
- Czy użytkownicy będą importowali istniejące klucze?
- Gdzie będą przechowywane klucze prywatne?
- Jak będą weryfikowane klucze publiczne?

### D02. Model uprawnień

- Czy lekarz ma mieć stały dostęp do dokumentacji pacjenta?
- Czy pacjent musi każdorazowo wyrażać zgodę na udostępnienie?
- Czy placówka ma zachowywać własną kopię wystawionych dokumentów?
- Czy rozdzielamy rolę placówki i indywidualnego lekarza?

### D03. Przechowywanie dokumentów

- Który węzeł odpowiada za pinning?
- Czy pliki są przechowywane jednocześnie na węźle pacjenta i placówki?
- Jak aplikacja przechowuje powiązania pomiędzy pacjentem, dokumentem a CID?
- Jak zapewnić dostępność dokumentacji po wyłączeniu jednego węzła?

### D04. Podpisywanie dokumentów

- Kto podpisuje dokument: lekarz czy placówka?
- Jak aplikacja weryfikuje uprawnienia wystawcy?
- Czy dopuszczamy podpisywanie dokumentów przez pacjenta?
- Jak rozróżniać oficjalne dokumenty medyczne od prywatnych plików?

### D05. Udostępnianie dokumentów

- Czy pacjent może samodzielnie udostępnić dokument innej placówce?
- Czy udostępnienie wymaga ponownego szyfrowania?
- Czy dostęp ma być ograniczony czasowo?

---

# 10. Wnioski końcowe

**GPG** jest mechanizmem szyfrowania i podpisywania danych. Umożliwia ochronę poufności dokumentów oraz kryptograficzną weryfikację ich pochodzenia, lecz nie zapewnia kompletnego modelu uprawnień EHR.

Dla demonstracyjnej implementacji systemu EHR rekomendowane jest zastosowanie:

**IPFS + GPG + lokalna logika ról i weryfikacja podpisów cyfrowych.**

Rozwiązanie pozwala:

1. Zachować zdecentralizowane przechowywanie i wymianę dokumentów.
2. Chronić dokumenty przed odszyfrowaniem przez innych pacjentów.
3. Podpisywać dokumenty wystawiane przez lekarzy.
4. Weryfikować kryptograficzne pochodzenie dokumentów.
5. Rozróżniać role pacjenta i placówki medycznej.
6. Przygotować działającą implementację demonstracyjną bez rozbudowanej infrastruktury centralnej.

Należy jednocześnie pamiętać, że decentralizacja infrastruktury nie usuwa potrzeby ustanowienia zasad zaufania i identyfikacji uprawnionych wystawców dokumentów.

---

# 11. Literatura i dokumentacja techniczna

## 11.1. IPFS

1. Benet J., *IPFS – Content Addressed, Versioned, P2P File System*, 2014.  
   https://arxiv.org/abs/1407.3561

2. IPFS Documentation – Concepts.  
   https://docs.ipfs.tech/concepts/

3. IPFS Documentation – Privacy and Encryption.  
   https://docs.ipfs.tech/concepts/privacy-and-encryption/

4. IPFS Documentation – Persistence.  
   https://docs.ipfs.tech/how-to/pin-files/

## 11.2. GPG / OpenPGP

5. GnuPG – Official Documentation.  
   https://gnupg.org/documentation/

6. OpenPGP Message Format – RFC 9580.  
   https://www.rfc-editor.org/rfc/rfc9580.html

## 11.3. EHR i IPFS

7. Reen G. S., Mohandas M., Venkatesan S., *Decentralized Patient Centric e-Health Record Management System using Blockchain and IPFS*, 2020.  
   https://arxiv.org/abs/2009.14285

---

## Status decyzji

| Element | Stan |
|---|---|
| Protokół rozproszonego przechowywania | IPFS |
| Mechanizm poufności | GPG – wstępnie rekomendowany |
| Mechanizm podpisów | GPG / OpenPGP – wstępnie rekomendowany |
| Rozdzielenie ról | Lokalna logika aplikacji i zaufane klucze |
| Centralny serwer autoryzacji | Nieprzewidziany |
| Centralna baza dokumentów | Nieprzewidziana |
| Liczba węzłów do demonstracji | Minimum 2 |
| Rodzaj danych testowych | Syntetyczne dane medyczne |
| Ostateczna architektura | Do zatwierdzenia przed implementacją |