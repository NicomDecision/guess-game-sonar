# НЕБОЩИТ

[English](README.md) · Українська

![НЕБОЩИТ — радар відстежує ціль над міським обрієм](docs/media/uk/banner.jpeg)

НЕБОЩИТ — гра на вгадування чисел у стилі радара для комп’ютера, термінала й мобільних пристроїв. Знаходьте цілі на радарі, звужуйте діапазон підказками «вище» і «нижче» та завершуйте кожну місію, поки не вичерпано спільний ліміт спроб або час.

## Встановлення й запуск

Linux (x86_64 та arm64) і macOS (Apple Silicon):

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/NicomUA/neboshchyt/HEAD/script/install.sh)"
```

Інсталятор перевіряє кожне завантаження за `SHA256SUMS` і налаштовує інтеграцію з робочим столом: локалізований запис застосунку та іконку на Linux і `Sky Shield.app` у `~/Applications` на macOS. Він встановлює `skyshield-game` у `~/.local/bin` (або `--prefix DIR` / `PREFIX`) і додає цей каталог до профілю оболонки за потреби; після першого встановлення перезапустіть оболонку. Використайте `-- --uninstall`, щоб видалити застосунок, зберігши налаштування й статистику.

```bash
skyshield-game                 # графічний інтерфейс
skyshield-game --cli           # термінальний інтерфейс
skyshield-game --level hard    # одразу «Нічна варта»
```

У термінальному інтерфейсі керуйте стрілками, підтверджуйте Enter, а Esc повертає назад; Esc під час місії запитує вихід. Введіть число й натисніть Enter, щоб зробити спробу. У налаштуваннях CLI стрілками Left/Right змінюються гучність і фоновий трек. У графічному інтерфейсі натискайте кнопку з числом або вводьте число, коли максимум місії не більший за 10.

### Homebrew (macOS)

```bash
brew tap NicomUA/tap
brew install --cask NicomUA/tap/neboshchyt
```

Якщо `NicomUA/tap` уже підключено, пропустіть першу команду. Cask встановлює `Sky Shield.app` (українською відображається як НЕБОЩИТ) у `/Applications` і додає `skyshield-game` до `PATH`. Збірка не підписана й не нотаризована; якщо Gatekeeper блокує перший запуск, очистьте прапорець карантину:

```bash
xattr -dr com.apple.quarantine "/Applications/Sky Shield.app"
```

Оновлення: `brew upgrade --cask neboshchyt`. Видалення: `brew uninstall --cask neboshchyt`.

## Скриншоти

«Нічна варта» на комп’ютері, у терміналі та налаштування Android — українською.

|                            [Комп’ютер](docs/media/uk/desktop-night-watch.png)                             |                                     [Мобільний](docs/media/uk/android-settings.png)                                      |
| :-------------------------------------------------------------------------------------------------------: | :----------------------------------------------------------------------------------------------------------------------: |
| ![Українська «Нічна варта» на комп’ютері з радаром і сіткою чисел](docs/media/uk/desktop-night-watch.png) | ![Українські налаштування Android з мовою, виглядом, темою, фоновим треком і звуком](docs/media/uk/android-settings.png) |

### Термінал

![Українська «Нічна варта» в терміналі з радаром, цілями й сіткою чисел](docs/media/uk/cli-night-watch.png)

Скріншоти ілюстративні та можуть показувати старі ліміти спроб; актуальні значення наведено в таблиці місій.

## Місії

| Місія          | Прапорець | Діапазон | Цілі | Спільні спроби | Час        | Кнопки чисел |
| -------------- | --------- | -------- | ---: | -------------: | ---------- | -----------: |
| Тренування     | `easy`    | 1–10     |    1 |   Без обмежень | Секундомір |           10 |
| Патруль        | `medium`  | 1–50     |    3 |             24 | 3:00       |           20 |
| Нічна варта    | `hard`    | 1–100    |    5 |             15 | 2:00       |           20 |
| Останній рубіж | `extreme` | 1–250    |   10 |             20 | 1:30       |           20 |

- Варіанти вибираються з початкового діапазону місії й завжди містять ціль. Промахи звужують показаний активний діапазон, а не пул варіантів; історії невдалих спроб скидаються для кожної цілі.
- Кожна дійсна спроба коштує одну спробу. Повторна неправильна спроба для тієї самої цілі коштує додатково ще одну в «Нічній варті» та «Останньому рубежі».
- Після влучання наступна ціль починається з початкового діапазону; спільні спроби й час продовжуються між цілями.
- CLI також приймає будь-яке введене число в початковому діапазоні місії.
- Власна місія дає змогу вибрати діапазон (1–255), кількість цілей (до 48), спільні спроби, рух цілей і ліміт часу.
- Годинник місії стартує на першому активному кадрі гри (у CLI — одразу), зупиняється поза грою та зупиняється після перемоги або поразки.

## Налаштування й дані

- Мови: англійська, українська, французька, іспанська, польська. За замовчуванням гра йде за мовою ОС і повертається до англійської.
- Вигляд: Авто (як в ОС), Темна або Світла, чотири пари тем.
- Окремі перемикачі фонового звуку та звукових ефектів, п’ять варіантів фонового треку (Original, Fall No More, Tears in Rain, Retro Wave, Phantom), вібрація на мобільних пристроях і зменшення руху. Фоновий звук і ефекти за замовчуванням мають гучність 20% і 70%; звук і вібрація увімкнені за замовчуванням.
- Налаштування й статистика місій на комп’ютері зберігаються в `~/.skyshield-game/` або `$XDG_DATA_HOME/skyshield-game/`: `settings.json` та `missions.json`. Наявні файли один раз переносяться з попереднього каталогу `guess-game-sonar` або застарілого `guess-game`; старі агрегати з `stats.json` не імпортуються.

Гра не збирає й не надсилає персональних даних; деталі — в [політиці конфіденційності](docs/PRIVACY.md).

Рядок `PATH`, який додав інсталятор, залишається; видаліть блок `# Added by the skyshield-game installer`, якщо додали його лише для цієї гри. Налаштування й статистика в `~/.skyshield-game/` (або `$XDG_DATA_HOME/skyshield-game`) зберігаються; видаліть цей каталог, щоб прибрати їх.

Інші способи видалення: Android — `adb uninstall ua.com.nicom.skyshield`, iOS — видалити застосунок. Новий мобільний ID робить це окремим застосунком, тому дані старого мобільного застосунку не переносяться автоматично.

## Збірка й запуск

Потрібен стабільний Rust (видання 2024). Для збірки комп’ютерної версії на Linux потрібні `libfontconfig1-dev`, `libxcb1-dev`, `libxkbcommon-dev` і `libxkbcommon-x11-dev`.

```bash
cargo run --locked                   # графічний інтерфейс
cargo run --locked -- --cli          # термінальний інтерфейс
cargo build --locked --release       # target/release/skyshield-game
```

Бінарник релізу — `target/release/skyshield-game`. Щоб зібрати macOS `.app` із готового бінарника, запустіть `script/make-macos-app.sh target/release/skyshield-game skyshield-game-macos.zip`.

## Android

Сенсорний GPUI-фронтенд у `crates/skyshield-mobile`, збирається Gradle у `android/`. ID застосунку — `ua.com.nicom.skyshield`. Потрібні JDK 17, Android SDK 36, Build-Tools 36.0.0, NDK 27.3.13750724 і пристрій або емулятор ARM64. Пакети SDK, змінні середовища й повні команди наведено в [розділі Android англійською](README.md#android).

```bash
script/run-android-emulator.sh --debug
```

APK релізів підписані debug-ключем, тому не покладайтеся на них для оновлення поверх попередніх збірок CI. GitHub Releases містять `skyshield-game-android-arm64.apk`.

## iOS

Потрібні macOS, Xcode 15+, XcodeGen і iOS 16+ на пристрої. Intel-симулятори не підтримуються.

```bash
brew install xcodegen
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
script/run-ios-sim.sh
```

`script/run-ios-sim.sh` збирає застосунок, встановлює його в симулятор і запускає; `--release` збирає конфігурацію Release, `--logs` показує вивід застосунку. Для фізичного пристрою згенеруйте проєкт командою `xcodegen generate --spec ios/project.yml` і налаштуйте підпис у Xcode. ID пакета — `ua.com.nicom.skyshield`.

GitHub Releases містять `skyshield-game-ios-simulator.zip` для симуляторів Apple Silicon. Розпакуйте його, потім:

```bash
xcrun simctl install booted SkyShield.app
xcrun simctl launch booted ua.com.nicom.skyshield
```

Збірка для фізичного пристрою зараз вимкнена в CI, тому релізи не містять device IPA; непідписаний device IPA усе одно потребував би підпису Apple перед встановленням на iPhone.

## Тести

```bash
cargo test --workspace
cargo test -p skyshield-game-android --features test-support
./android/gradlew -p android :app:testDebugUnitTest
```

## Огляд репозиторію

- [`crates/skyshield-core/`](crates/skyshield-core/) — чисті правила місій, стан застосунку, налаштування й звук.
- [`crates/skyshield-locales/`](crates/skyshield-locales/) — каталоги перекладів.
- [`crates/skyshield-components/`](crates/skyshield-components/) — спільні GPUI-компоненти, теми, іконки, шрифти й спрайти.
- [`crates/skyshield-cli/`](crates/skyshield-cli/) — термінальний інтерфейс.
- [`crates/skyshield-desktop/`](crates/skyshield-desktop/) — бінарник графічного інтерфейсу (`skyshield-game`).
- [`crates/skyshield-mobile/`](crates/skyshield-mobile/) — сенсорний фронтенд і нативні точки входу. [`android/`](android/) та [`ios/`](ios/) містять платформні хости.
- [`docs/`](docs/README.md) — архітектура, [платформи й релізи](docs/platforms.md), [політика конфіденційності](docs/PRIVACY.md) та [дизайн-специфікація](docs/design/DESIGN_HANDOFF.md).
