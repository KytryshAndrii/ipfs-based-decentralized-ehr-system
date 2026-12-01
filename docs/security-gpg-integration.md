# Integracja OpenPGP jako osobnej warstwy (role: lekarz / placówka i pacjent)

> **Stan:** propozycja projektowa z 16.11.2026, zaktualizowana 01.12.2026. Prawo odczytu daje podpisany i zaszyfrowany manifest FHIR (sekcja 4). Miejsca oznaczone *(do weryfikacji)* pochodzą z rozeznania z 16.11.2026.
>
> Dokument rozwija analizę z `docs/phase-1.1-planning-role-models.md` (wariant IPFS + GPG) i pokazuje, **jak wpiąć warstwę bezpieczeństwa w istniejący kod bez przepisywania crate'ów `ipfs-*`**.

## 1. Zasada: warstwa nad IPFS, nie w IPFS

```text
ehr-cli  (main.rs → services::SecurityService, EhrService)          NOWE serwisy
   │
ehr-security  (nowy crate: tożsamość, OpenPGP, wizytówki)              NOWY
   │  szyfrogram + manifest (zwykłe bajty)
ehr-core      (M9: manifest, rejestr pacjent ↔ dokument ↔ CID)
   │
ipfs-unixfs → ipfs-store → ipfs-bitswap / ipfs-network              BEZ ZMIAN
```

- Warstwa bezpieczeństwa **produkuje i konsumuje zwykłe bajty**. Dla IPFS szyfrogram jest takim samym plikiem jak każdy inny: `ipfs_unixfs::add_file`, `cat`, `provide`, `fetch` działają bez zmian.
- **Szyfrowanie przed haszowaniem** (encrypt-then-hash): CID jest liczony z szyfrogramu. Blockstore i Bitswap nadal weryfikują integralność, a węzeł przechowujący blok nie potrzebuje żadnych kluczy.
- Zależność jest jednokierunkowa: `ehr-security` korzysta z klucza węzła (`libp2p-identity`). Żaden crate `ipfs-*` nie zależy od `ehr-security`.

## 2. Podział odpowiedzialności

| Pytanie | Mechanizm | Gdzie sprawdzane |
|---|---|---|
| Kto może **odczytać treść**? | OpenPGP: szyfr hybrydowy, klucz sesji opakowany dla każdego odbiorcy | przy odszyfrowaniu, lokalnie u odbiorcy |
| Kto **wystawił** dokument? | OpenPGP: podpis wystawcy wewnątrz szyfrogramu | po odszyfrowaniu |
| Czy wystawca jest **lekarzem z kontaktów** pacjenta? | wizytówka z zaproszenia (DID + klucz OpenPGP, podpisane kluczem węzła) | przy przyjęciu manifestu |
| Czy pacjent **ma prawo** odczytać dokument? | podpisany manifest FHIR: `subject` = DID pacjenta, `attachment.url` = CID dokumentu, `valid-until` | przy przyjęciu manifestu i przy otwarciu dokumentu |
| Czy bajty są **nienaruszone**? | CID (już jest) | Blockstore, Bitswap |

Szyfrowanie chroni poufność (kto zna CID, pobierze tylko szyfrogram). Podpis lekarza w szyfrogramie i w manifeście wiąże treść z wystawcą, a wizytówka wiąże klucz OpenPGP z DID lekarza.

## 3. Tożsamość: jeden klucz węzła = DID

- Węzeł ma już klucz Ed25519 w `./tmp/node-key.pb` (`ipfs_network::identity::load_or_create`). Z tego samego klucza publicznego powstaje **`did:key`**:
  `did:key:z` + base58btc(`0xed 0x01` + 32 bajty klucza publicznego) → `did:key:z6Mk...`.
- Mapowanie PeerId ↔ did:key jest odwracalne (PeerId Ed25519 zawiera klucz publiczny), więc **tożsamość sieciowa i tożsamość w dokumentach to ten sam podmiot**. Wiadomości protokołów EHR i wizytówki podpisuje klucz węzła (`Keypair::sign`), weryfikuje `PublicKey::verify` z `libp2p-identity`. Nie trzeba nowej biblioteki kryptograficznej.
- **Klucz OpenPGP jest osobny** (podpis + podklucz szyfrujący), bo Ed25519 węzła nie szyfruje. Powiązanie robi krótki rekord „ten odcisk klucza OpenPGP należy do tego DID”, podpisany kluczem węzła. Rekord jest zwykłym blokiem w IPFS i trafia do lokalnego rejestru zaufania.

Potrzebne są dwie małe funkcje (`did_from_keypair`, `public_key_from_did`) w nowym crate; `ipfs-network` się nie zmienia.

## 4. Role i prawo odczytu bez serwera centralnego

> **Uproszczenie przyjęte w pracy:** placówka i lekarz to **jeden węzeł** (jeden klucz, jeden adres). Szczegóły i kolejność prac: `docs/phase-9-ehr-delivery-plan.md`.

Rola jest ustalona przy kompilacji: osobne programy lekarza i pacjenta. Program pacjenta nie wystawia i nie zmienia dokumentów. Pacjent przyjmuje dokumenty tylko od lekarzy ze swoich kontaktów, czyli z wizytówek otrzymanych w zaproszeniu.

Prawo odczytu daje **manifest FHIR `DocumentReference`**, podpisany kluczem OpenPGP lekarza i zaszyfrowany dla pacjenta i lekarza. Pacjent sprawdza w nim:

- `author` = DID lekarza z kontaktów (podpis lekarza w szyfrogramie manifestu),
- `subject` = własny DID,
- `attachment.url` = `ipfs://<CID dokumentu>`,
- `valid-until` (20 lat od wystawienia, UTC) jeszcze nie minął.

Przy otwarciu dokumentu pacjent sprawdza ponownie własny DID i termin, a po odszyfrowaniu podpis lekarza w szyfrogramie dokumentu. Bloki mogą przyjść od dowolnego dostawcy (lekarz, replika), bo poprawność bloków gwarantuje CID, a autentyczność treści podpis lekarza.

## 5. Szyfrowanie i podpis: OpenPGP

| | `pgp` (rPGP) | `sequoia-openpgp` | binarka `gpg` |
|---|---|---|---|
| Licencja | MIT / Apache-2.0 | LGPL-2.0+ | GPL (osobny proces) |
| Zależności systemowe | brak (czysty Rust) | domyślnie biblioteka C `nettle` | zainstalowany GnuPG, keyring, agent |
| Wielu odbiorców | `MessageBuilder` + `encrypt_to_key` dla każdego | tak | `-r A -r B` |
| Testy automatyczne | proste | proste | kruche (stan keyringu, parsowanie wyjścia) |

**Rekomendacja: rPGP** (`pgp`, wersja 0.21.x *do weryfikacji*; wymaga Rust ≥ 1.88, w projekcie jest 1.98.1). Czysty Rust, bez bibliotek systemowych na trzech maszynach demonstracyjnych, a wynik da się odszyfrować zwykłym `gpg`, co pokazuje „zgodność z GPG”. Dla zgodności z GnuPG: klucze v4 i pakiet SEIPD v1 *(do weryfikacji)*.

Model szyfrowania jest hybrydowy i OpenPGP robi go natywnie: jeden losowy klucz sesji szyfruje treść, a dla każdego odbiorcy powstaje osobny pakiet z tym kluczem opakowanym jego kluczem publicznym.

## 6. Przepływy

### 6.0. Rejestracja pacjenta (jednorazowo): skąd lekarz zna DID pacjenta

`provide` w IPFS **nie jest adresowane**: ogłasza w DHT „mam CID X”, a pobiera ten, kto zna CID. Lekarz nie wskazuje więc PeerId pacjenta, żeby coś „dostarczyć”. Dane pacjenta są mu potrzebne do trzech innych rzeczy: zaszyfrowania dokumentu (klucz publiczny OpenPGP), wpisania DID pacjenta jako `subject` manifestu i weryfikacji podpisu żądania skrzynki (klucz publiczny jest w DID).

1. Pacjent uruchamia `ehr-cli identity contact`: wizytówka `{ did, klucz publiczny OpenPGP, podpisane kluczem węzła powiązanie „ten odcisk należy do tego DID”, opcjonalnie multiaddr }` jako tekst albo kod QR.
2. Przy wizycie w placówce lekarz importuje wizytówkę: `ehr-cli contact add <wizytówka>` (lokalna książka kontaktów `./data/contacts`). Weryfikacja twarzą w twarz zastępuje urząd certyfikacji.
3. **PeerId wynika z DID** (klucz Ed25519 jest w obu), więc adresu pacjenta można szukać w DHT po PeerId, a wizytówka może go podać jako wskazówkę.

### 6.1. Lekarz wystawia dokument pacjentowi

```text
plik → podpis OpenPGP lekarza → szyfrowanie dla {pacjent, placówka}
     → szyfrogram → ipfs_unixfs::add_file → CID_doc
manifest FHIR { attachment.url: ipfs://CID_doc, subject: DID pacjenta,
                author: DID lekarza, kategoria, data, valid-until }
     → podpis OpenPGP lekarza → szyfrowanie dla {pacjent, lekarz}
     → ipfs_unixfs::add_file → CID_manifest → provide
```

### 6.2. Pacjent odbiera

`fetch CID_manifest` → odszyfrowanie własnym kluczem → weryfikacja podpisu lekarza z kontaktów → sprawdzenie `subject` i `valid-until` → wpis w indeksie. Przy otwarciu: `fetch CID_doc` → odszyfrowanie → weryfikacja podpisu lekarza.

### 6.3. Zmiana dokumentu i dostęp innego lekarza (tylko lekarz)

Pacjent **nie udostępnia** dokumentów. Zmiany i nowe uprawnienia wprowadza wyłącznie lekarz:

1. **Zmiana:** bloki w IPFS są niezmienne, więc „zmiana” to nowa wersja. Lekarz podpisuje i szyfruje plik od nowa → nowy CID; nowy manifest wskazuje poprzedni (`prev`). Pacjent zobaczy nową wersję przy kolejnym `inbox sync` (6.4).
2. **Dostęp innego lekarza:** poza zakresem pracy (jeden węzeł lekarza, decyzja D05). Możliwe rozszerzenie: lekarz A szyfruje dokument ponownie dla {pacjent, A, B} → nowy CID.

Ponowne szyfrowanie zamiast dopisania opakowanego klucza: jest proste, a dopisanie pakietu do istniejącego szyfrogramu i tak zmieniłoby CID. Wariant z kluczem w osobnym małym bloku („koperta klucza”), przy którym CID danych się nie zmienia, zostaje jako możliwe rozszerzenie (decyzja D05).

**Kopia pliku u innej osoby.** Blok lub plik pacjenta może leżeć na urządzeniu innego pacjenta (węzeł przechowuje i ogłasza bloki, Bitswap wydaje je każdemu). To akceptowane: ma tam wyłącznie szyfrogram. Bez klucza prywatnego odbiorcy nie odszyfruje go (OpenPGP), a podpis lekarza uniemożliwia podmianę treści bez wykrycia (podpis + CID).

### 6.4. Jak pacjent dowiaduje się o dokumencie (pobieranie od znanego węzła)

Lekarz **nie łączy się z pacjentem**: nie zna jego adresu, a pacjent może być wyłączony. Pacjent zna adres węzła lekarza z wizytówki (6.0) i sam do niego dzwoni.

1. Przy wystawieniu dokumentu lekarz dopisuje wpis do swojego indeksu (nazwa pliku, `CID_manifest`, numer kolejny) pod DID pacjenta.
2. Pacjent uruchamia `inbox sync` (przy starcie aplikacji albo co N sekund). Węzeł łączy się z lekarzem (adres z wizytówki) i przez `/ehr/inbox/1.0.0` pyta: „co masz dla DID X?”. Zapytanie jest **podpisane kluczem pacjenta**, więc lekarz odpowiada tylko właścicielowi DID.
3. Lekarz odpowiada podpisaną listą `[(numer, CID_manifest, data)]`. Pacjent weryfikuje podpis odpowiedzi, pobiera manifest (`fetch`), odszyfrowuje go, sprawdza (sekcja 4) i zapisuje w swoim indeksie nazwę pliku. Dokument pobiera dopiero przy otwarciu.
4. **Hook** po zweryfikowanym wpisie: komunikat `[INBOX] NEW "<nazwa pliku>" verified`.

Pacjent nie zna CID i nie musi: dostaje go w kroku 3 i widzi tylko nazwę pliku. Lekarz nie zna adresu pacjenta i nie musi.

**Imię i nazwisko** nigdy nie trafiają do IPFS ani do manifestu. Lekarz widzi je z lokalnej książki kontaktów (`DID -> imię, nazwisko`, wypełnionej przy rejestracji na podstawie dokumentu tożsamości okazanego osobiście). Nazwa pliku jest wewnątrz zaszyfrowanego manifestu.

Ograniczenia: pobranie działa tylko, gdy węzeł lekarza jest włączony i osiągalny; przy wielu węzłach można dodać marker w DHT (`hash("ehr-inbox" + DID)` ogłaszany przez `provide`) jako wariant poza zakresem pracy.

### 6.5. Cały przepływ: od wystawienia do odczytu

```text
LEKARZ (węzeł D, także placówka)                         PACJENT (węzeł P)
────────────────────────────────                         ─────────────────
[jednorazowo] contact add <wizytówka pacjenta>  <──────  identity contact (DID, klucz PGP)
              wizytówka lekarza (adres D)       ──────>  contact add (adres D = bootstrap, DID D zaufany)

doc issue badanie.pdf --patient <DID P> --name "..."
 1. podpis OpenPGP lekarza + szyfrowanie dla {P, lekarz} -> szyfrogram
 2. add_file (stały chunker)               -> CID_doc
 3. manifest FHIR (podpisany, zaszyfrowany) {nazwa, CID_doc, subject = DID P,
    valid-until} -> CID_manifest
 4. provide: bloki dokumentu i manifestu
 5. wpis w indeksie lekarza
                                                                6. inbox sync: połączenie P -> D (adres z wizytówki)
                                                                   żądanie podpisane przez P, odpowiedź podpisana przez D
                                                                7. fetch CID_manifest, odszyfrowanie, podpis D,
                                                                   subject = P, valid-until, wpis w indeksie P
                                                                8. doc open "<nazwa>": fetch CID_doc (Bitswap, fale po 64 bloki)
                                                                9. odszyfrowanie kluczem prywatnym P, weryfikacja podpisu D
                                                               10. odczyt / pobranie (tylko tyle)
```

Zależność praktyczna: pobranie działa, dopóki węzeł lekarza jest włączony (jeden węzeł, brak kopii zapasowej). Pacjent po pobraniu może ogłaszać własną kopię (szyfrogram, który i tak odczyta tylko odbiorca).

## 7. Co dokładnie dochodzi w kodzie

| Miejsce | Zmiana | Istniejący kod |
|---|---|---|
| `crates/ehr-security` (nowy) | `identity.rs` (did:key), `pgp.rs` (klucze, szyfrowanie, podpis), `card.rs` (wizytówka: powiązanie DID ↔ OpenPGP), `envelope.rs` (podpisane wiadomości), `models.rs`, `consts.rs`, `error.rs` | bez zmian |
| `crates/ehr-core` (M9) | manifest FHIR `DocumentReference` (`author`, `subject`, `attachment.url`, `valid-until`) | pusty szablon |
| `apps/ehr-cli/src/services/security_service.rs` (nowy) | serwis łączący `ehr-security` z `IpfsService` | `IpfsService`, `NetworkService` bez zmian |
| `apps/ehr-cli/src/main.rs` | nowe podkomendy (niżej) | istniejące komendy bez zmian |
| `ipfs-store` | bez zmian; nowe dane to zwykłe bloki i pliki w `./data` | — |
| `ipfs-bitswap`, `ipfs-network`, `ipfs-unixfs`, `ipfs-cid` | **bez zmian** | — |

Proponowane komendy:

```text
ehr-cli identity did                              # DID węzła
ehr-cli identity contact                          # wizytówka: DID + klucz publiczny OpenPGP (tekst / QR)
ehr-cli contact add <wizytówka>                   # książka kontaktów lekarza
ehr-cli key generate | key export | key import <plik>
ehr-cli doc issue <plik> --patient <DID>          # podpis + szyfrowanie + add + manifest
ehr-cli doc open <CID-manifestu> <plik-wyjściowy> # weryfikacja + odszyfrowanie
ehr-cli doc update <CID-manifestu> <plik>         # tylko lekarz: nowa wersja (prev = stary manifest)
```

### 7.1. Jedyne miejsce, gdzie warstwa mogłaby wejść głębiej (opcjonalne)

Serwer Bitswap wydaje dziś ogłoszone bloki każdemu połączonemu peerowi. Kontrola „komu wydać blok” na poziomie Bitswap wymagałaby przekazania `PeerId` do `BlockSource` (dziś trait go nie dostaje), czyli zmiany sygnatury w `ipfs-bitswap`. **Nie jest to potrzebne do poufności**: bloki są szyfrogramem, a scenariusz T05 („pacjent B pobiera szyfrogram pacjenta A”) może się udać z założenia. Zostaje jako utwardzenie na później (ukrywa, że dokument istnieje), a nie jako część tej warstwy.

## 8. Skutki dla UnixFS i deduplikacji

- Losowy klucz sesji oznacza, że ten sam dokument zaszyfrowany dwa razy daje **różne szyfrogramy i różne CID**. Deduplikacja bloków między wersjami zaszyfrowanego dokumentu nie działa.
- **Decyzja: rezygnujemy z chunkera Rabina, zostaje wyłącznie stały chunker (`size-262144`).**
  <!-- Dlaczego: (1) w tym systemie każdy dokument jest szyfrogramem, a Rabin dzieli po treści i
  daje korzyść (reużycie bloków po wstawce) tylko dla jawnych danych z powtarzalnymi fragmentami;
  szyfrogram z losowym kluczem sesji jest pseudolosowy, więc granice Rabina nie "odnajdują się"
  i każdy blok jest inny. (2) Rabin kosztuje czas procesora (100 MB: 9,0 s zamiast 5,3 s przy
  stałym) i ok. 3x więcej bloków (1231 zamiast 386 dla 100 MB), a liczba bloków to koszt `provide`,
  `fetch` i miejsca w bazie. (3) Jeden chunker oznacza mniej kodu i brak wyboru po rozszerzeniu
  (`Chunker::for_path` błędnie traktuje przemianowane pliki). (4) Deduplikacja po szyfrowaniu
  jest niemożliwa z założenia (sekcja poniżej: szyfrowanie zbieżne jest niedopuszczalne w EHR). -->
  Zakres zmiany (jeszcze niewykonanej w kodzie): usunięcie `Chunker::Rabin`, `Chunker::for_path`, tablic Rabina i stałych `RABIN_*` z `ipfs-unixfs`, a z testów i skryptów: wzorce CID Rabina w `unixfs-unit-test.rs` oraz scenariusz C (`--chunker=rabin`) w `test-kubo-unixfs-interop.sh`. Zgodność z Kubo zostaje dla `size-262144`. Pliki z Kubo wykonane Rabinem nadal da się **czytać** (`cat` nie zależy od chunkera), tylko Rust już ich tak nie tworzy.
- Szyfrowanie zbieżne (klucz wyliczany z treści) przywróciłoby deduplikację, ale ujawnia, że dwie osoby mają ten sam dokument. W EHR jest to niedopuszczalne.

## 9. Testy

Scenariusze T01–T10 z `phase-1.1` przechodzą bez zmian.

Warstwy testów jak w projekcie: jednostkowe w `crates/ehr-security/tests/`, integracyjne na procesach `ehr-cli` (placówka + 2 pacjentów), a interoperacyjność: szyfrogram z aplikacji odszyfrowany przez `gpg --decrypt` i odwrotnie.

## 10. Ograniczenia, które trzeba opisać w pracy

- Nie ma cofnięcia dostępu: manifest jest ważny do `valid-until`, a pobranych i odszyfrowanych kopii nie da się odebrać; skuteczne jest tylko szyfrowanie przyszłych wersji bez danego odbiorcy.
- Utrata klucza prywatnego OpenPGP oznacza utratę dostępu do dokumentów; potrzebna kopia zapasowa klucza.
- Zaufanie do lekarza ustanawia pacjent, przyjmując zaproszenie (wizytówkę). Nie ma urzędu certyfikacji.
- Manifest i rekord dostawcy w DHT ujawniają metadane (kto ma jaki CID). W manifeście nie może być nazwisk, PESEL ani rozpoznań w postaci jawnej.
- Klucz węzła podpisuje wiadomości i wizytówki; w profilu EHR jest zaszyfrowany hasłem (`keys/node-key.enc`).

## 11. Kolejność prac (propozycja)

1. `ehr-security::identity` + `ehr-cli identity did` (mały, sprawdzalny krok).
2. OpenPGP: klucze, szyfrowanie dla wielu odbiorców, podpis; testy T01–T10.
3. Manifest w `ehr-core` (M9) i komendy `doc issue / open / update`.
4. Demonstracja na trzech maszynach (M10).

## 12. Decyzje (rozstrzygnięte dla pracy dyplomowej)

- **D01** klucze OpenPGP generuje aplikacja (`ehr-<doctor|patient>-data/keys/`, tryb `0600`); import z GnuPG poza zakresem.
- **D02** prawo odczytu obejmuje jeden dokument (CID w `attachment.url` manifestu) i wystawia je lekarz.
- **D04** dokumenty podpisuje lekarz; pacjent niczego nie podpisuje poza żądaniem skrzynki.
- **D05** udostępnianie innemu lekarzowi: **poza zakresem** (jeden węzeł lekarza). Komendy `doc grant` nie ma.
- Format wiadomości: JSON (`serde_json`), podpis liczony nad dokładnymi bajtami przesyłanego ładunku (bez kanonikalizacji). DAG-CBOR odrzucony: wymaga kodera, którego nie ma w projekcie.

## 13. Źródła

- did:key: <https://w3c-ccg.github.io/did-key-spec>; PeerId: <https://github.com/libp2p/specs/blob/master/peer-ids/peer-ids.md>
- OpenPGP: RFC 9580; <https://github.com/rpgp/rpgp>, <https://docs.rs/pgp/latest/pgp/composed/struct.MessageBuilder.html>, <https://docs.rs/crate/sequoia-openpgp/latest/features>
