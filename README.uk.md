# НЕБОЩИТ

[English](README.md) · Українська

НЕБОЩИТ — гра на вгадування чисел у стилі радара. Знаходьте приховані числа, орієнтуючись на підказки «вище» і «нижче». У складніших місіях потрібно знайти кілька цілей за обмежену кількість спроб і часу.

Гра має графічний і термінальний режими для комп’ютера, а також сенсорний інтерфейс для Android та iOS. У власній місії можна налаштувати діапазон чисел, кількість цілей, спроби й час.

![Графічний і термінальний інтерфейси гри](assets/game.png)

## Встановлення на Linux і macOS

Інсталятор підтримує Linux (x86_64 та ARM64) і macOS (Apple Silicon):

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/NicomUA/neboshchyt/HEAD/script/install.sh)"
```

Запустіть `skyshield-game` для графічного режиму або `skyshield-game --cli` для гри в терміналі. Щоб одразу почати місію, додайте `--level easy`, `--level medium`, `--level hard` або `--level extreme`.

### Homebrew (macOS)

```bash
brew tap NicomUA/tap
brew install --cask NicomUA/tap/neboshchyt
```

Якщо `NicomUA/tap` уже підключено, пропустіть першу команду. Homebrew встановлює `Sky Shield.app` у `/Applications` і додає команду `skyshield-game`. Інструкції з оновлення, видалення та першого запуску дивіться в [розділі Homebrew англійською](README.md#homebrew-macos).

## Мобільні версії та збірка

- [Випуски на GitHub](https://github.com/NicomUA/neboshchyt/releases) містять APK для Android (ARM64) і ZIP для симулятора iOS на Apple Silicon.
- [Збірка з вихідного коду](README.md#build-and-run), [Android](README.md#android), [iOS](README.md#ios) та [тести](README.md#testing) — в англійському README.
- [Документація проєкту](docs/README.md) — правила гри, архітектура й підтримувані платформи.
