# Lumen Dive

**Lokalny asystent pulpitu dla Windows x64.** Napisany w Rust, z małym paskiem nad aplikacjami, rozpoznawaniem polskiej mowy i sterowaniem interfejsem. Niezależny projekt inspirowany Skydive. Nie wymaga konta OpenAI, abonamentu ani klucza API.

[Wydania Windows](https://github.com/barury11/LumenDive/releases) · [Kompilacje i testy](https://github.com/barury11/LumenDive/actions/workflows/windows.yml)

<details>
<summary>Podgląd paska i ustawień</summary>

![Ustawienia Lumen Dive](docs/setup.png)

Widok testowy aplikacji z symulowaną listą modeli. Na Windowsie przezroczyste tło odsłania pulpit.

</details>

## Start

1. Rozpakuj archiwum wydania. Uruchom zwykłym kontem **LumenDive.exe**. Program jest niepodpisany. Używaj Windows 11 lub Windows 10 2004+ i sterownika grafiki z OpenGL.
2. Jeśli masz już Ollamę i Qwen 3.5 z Lumena, wystarczy uruchomić Ollamę. W przeciwnym razie zainstaluj [Ollamę dla Windows](https://ollama.com/download/windows) i kliknij **Odśwież** w ustawieniach Dive.
3. Wybierz **4B** i kliknij **Pobierz model**. Wariant 2B przydaje się przy ograniczonych zasobach, a 9B może pomóc odczytać złożony ekran kosztem czasu i pamięci. Instalujesz tylko wybrane modele. Dostępne tagi to qwen3.5:4b, qwen3.5:9b i qwen3.5:2b. Pobieranie modeli jest obsługiwane przez Ollamę.
4. Zacznij w trybie **Pokaż**. Otwórz np. Notatnik na ekranie głównym. Kliknij pole na pasku i napisz „Wskaż menu Plik”. W trybie **Działaj** wydaj polecenie „Kliknij Plik”. Przejrzyj cel i zatwierdź krok.
5. Pakiet głosowy PL jest opcjonalny. Pobierz go w ustawieniach i włącz mikrofon. Wyraźnie oddzielaj zdania pauzami. Zakończone frazy trafiają od razu do asystenta. Mówienie działa lokalnie przez Vosk. Nie potrzeba Pythona.

## Sterowanie

| Sterowanie | Działanie |
| --- | --- |
| Kliknięcie znaku po lewej | Ustawienia i wybór trybu |
| Przeciągnięcie znaku | Przesunięcie paska |
| Ctrl + Shift + Spacja | Przywołanie lub zwinięcie paska |
| Ctrl + Shift + D | Mikrofon z dowolnej aplikacji |
| Ctrl + D | Mikrofon w oknie Dive |
| Enter | Wysłanie polecenia lub korekty |
| Stop lub dwukrotne Esc w ciągu sekundy | Koniec zadania i wyłączenie mikrofonu |
| „Wyczyść” | Usunięcie adnotacji |
| „Nowa sesja” | Wyczyszczenie historii w pamięci |
| =tekst | Podgląd dosłownego wpisywania do poprzedniego okna w trybie Działaj |

**Zwinięcie paska nie wyłącza mikrofonu.** Kiedy jest włączony, widać falę. Użyj Stop, by zakończyć zadanie. Zamknięcie programu jest dostępne w ustawieniach lub przez Alt+F4 na pasku.

## Jak to działa

- Po wysłaniu polecenia Dive przechwytuje obraz **całego monitora głównego**. Podczas częściowej transkrypcji przygotowuje kolejne klatki. Do lokalnego modelu wysyła wybraną klatkę na krok. Nie jest to ciągłe wideo wejściowe do modelu. Po ruchu analizuje nowy widok. Tekst i głos można przeplatać.
- Windows UI Automation dostarcza etykiety i pozycje kontrolek, jeśli aplikacja je udostępnia. Możesz to wyłączyć. Przy jednoznacznej nazwie polecenia „pokaż”, „wskaż” i „kliknij” mogą wskazać kontrolkę bez oczekiwania na generację. Można poprosić o kilka oznaczeń naraz (do sześciu) lub powiedzieć „przewiń w dół”.
- **Pokaż** dopuszcza tylko odpowiedzi i adnotacje. **Działaj** może zaproponować kliknięcie, dwuklik, prawy przycisk, przeciąganie w obrębie okna, przewijanie, tekst Unicode i wybrane skróty. Przed akcją sprawdź komunikat. Opcjonalny **Auto** działa na czas zadania w bieżącym oknie. Po 1,8 s może przewinąć widok, użyć Tab, Shift+Tab, Page Up, Page Down i Ctrl+F lub otworzyć nazwane menu, np. „Plik” i „Widok”. Ruch myszy lub klawisz podczas odliczania przywraca zatwierdzanie. Tekst i pozostałe działania zawsze wymagają zgody.
- Przed wykonaniem program sprawdza okno docelowe i porównuje pomniejszony obraz z podglądem. Może przeoczyć małe zmiany. Zmiana widoku może przerwać krok. Wtedy wydaj polecenie ponownie. Model może się pomylić. Nie zatwierdzaj niejasnych operacji. Po 12 krokach zadanie jest przerywane.
- Używaj tylko do niepoufnych zadań. Nie otwieraj podczas sesji haseł, bankowości ani prywatnych danych. Nie używaj programu do zatwierdzania transakcji, wysyłania wiadomości ani pracy w terminalu. Ochrona pól hasła nie zapobiega pojawieniu się informacji na obrazie.
- Brak zdalnego sterowania, telemetrii i automatycznego startu. Połączenie modelu odbywa się przez HTTP do 127.0.0.1 na porcie 11434. Używaj zaufanej lokalnej instalacji Ollamy. Zrzuty, audio i historia nie są zapisywane przez Dive na dysku. Ustawienia i własne instrukcje są przechowywane jawnie w %LOCALAPPDATA%/LumenDive. Zewnętrzny silnik ma własne zasady pamięci i logów.
- Do pobrania zależności potrzebny jest internet. Instalator głosu korzysta z systemowych curl.exe i Windows PowerShell, pobiera bibliotekę Vosk 0.3.45 z PyPI i vosk-model-small-pl-0.22 z alphacephei.com, weryfikuje SHA-256 i rozpakowuje je w katalogu użytkownika. Informacje i licencje [Vosk](https://alphacephei.com/vosk/models) oraz [Qwen](https://ollama.com/library/qwen3.5). Wagi nie są częścią tego repozytorium.

## Ograniczenia

Wczesna wersja. Obraz zmniejszany jest do maksymalnie 1440 × 960. Bardzo małe elementy, przewijana zawartość, gry, okna uprzywilejowane, zabezpieczone powierzchnie i drugi monitor mogą nie działać. Przesuń pasek, jeśli zasłania cel. Nie ma gwarancji zgodności, jakości ani opóźnień oryginalnego Skydive. Głos jest transkrybowany po polsku, odpowiedzi są wyświetlane. Zatrzymanie unieważnia oczekujące odpowiedzi, ale serwer może jeszcze kończyć obliczenia lub pobieranie. Wykonanych operacji nie da się automatycznie cofnąć.

## Budowanie

Windows x64, Rust stable (co najmniej 1.89), narzędzia C++ MSVC i Windows SDK.

```powershell
cargo fmt --check
cargo test --locked --release
cargo build --locked --release
Start-Process .\target\release\lumen-dive.exe -ArgumentList --self-test -Wait -PassThru
```

Wersja bez Windows służy wyłącznie do testów logiki i układu interfejsu. Kod wejścia i przechwytywania działa tylko na Windows. Test własny sprawdza kodowanie obrazu, rysowanie, bufor GDI i składanie klawiszy bez naciskania ich ani nagrywania ekranu. Nie zastępuje testu na fizycznym komputerze.

GitHub Actions buduje paczkę z kodu na main i dodaje plik do wydań po ustawieniu nowego numeru w VERSION. Repozytorium nie zawiera prywatnych konfiguracji, nagrań ani modeli.
