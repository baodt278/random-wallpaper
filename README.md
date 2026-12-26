# Random Wallpaper

[Tiếng Việt](README.vi.md) · English

A new wallpaper and a new lock screen picture every time you log in, picked at random from your own folders or free pictures from the web. For Ubuntu 26.04 (GNOME 50) and Windows 11. Built with Rust and Tauri 2, with the design language of [UnixTerm](https://github.com/baodt278/unixterm). The interface is in English (default) and Vietnamese.

![Glass look](docs/glass.png)

## Install

Download the latest package from [Releases](https://github.com/baodt278/random-wallpaper/releases/latest).

**Ubuntu**

```bash
sudo apt install ./Random.Wallpaper_*_amd64.deb
```

Open **Random Wallpaper**, click **Install** on the In use tab, then log out and back in once. GNOME 50 has no separate lock screen picture, it always blurs the wallpaper; the small extension that comes with the app fixes that.

**Windows 11**: run the `.exe`. It is not code-signed, so SmartScreen may warn you: choose **More info → Run anyway**. If the lock screen keeps showing Windows Spotlight, open **Settings → Personalization → Lock screen** and choose **Picture**.

## Features

- **Change pictures every time I log in**: wallpaper, lock screen, or the same picture for both.
- **Your folders**, including subfolders. The pictures that come with the system are used at first.
- Every picture is used once before any is repeated.
- **Free pictures from the web** (all off by default, no API keys): Bing, Windows Spotlight, Unsplash (through Picsum), Wikimedia Commons, Wallhaven and NASA. The last three take a topic. Each source shows its progress while downloading. Up to 8 new pictures are fetched per source each time. They belong to their authors, so use them only as your own wallpaper.
- **Each source keeps** 10 to 100 pictures, 30 at first. Turn on **Delete web pictures after use** and a used picture is deleted, never shown again and never downloaded again. Pictures in your own folders are never deleted.
- **Your own sources**: paste the address of an RSS feed, a JSON API, a web page with links to large pictures, or a link that opens a picture directly.
- **Get new pictures** every day (a systemd timer or a Windows scheduled task, so nothing stays running), only when you log in, or only when you click **Download now**.
- **Pick from**: mix both (equal chances), only your folders, or only the web.
- Click a picture in **Pictures** to use it now or never pick it again.
- **Seven looks**: Classic, Modern, Flat, Claude, Glass, Windows and Ubuntu, each in light and dark.
- **Updates**: checks GitHub once a day and installs only when you click. Downloads are verified against GitHub's SHA-256. Turn it off in Settings.

## Known limits

- JPG and PNG, plus WebP on Ubuntu and BMP on Windows. No animated wallpapers.
- Pictures change at login, not when the computer wakes from sleep.
- Ubuntu: the password screen right after power-on belongs to the system (GDM) and is not changed.
- The lock screen extension is declared for GNOME 50 only. Check `src-tauri/extension/` before moving to a newer GNOME.

## Where your data lives

| What | Ubuntu | Windows |
| --- | --- | --- |
| Settings and state | `~/.config/random-wallpaper/` | `%APPDATA%\random-wallpaper\` |
| Thumbnails | `~/.cache/random-wallpaper/` | `%LOCALAPPDATA%\random-wallpaper\` |
| Web pictures | `~/.local/share/random-wallpaper/` | `%LOCALAPPDATA%\random-wallpaper\` |
| Start at login | `~/.config/autostart/random-wallpaper.desktop` | `HKCU\...\CurrentVersion\Run` |
| Daily download | `~/.config/systemd/user/random-wallpaper-download.timer` | Task Scheduler: Random Wallpaper Download |

The app goes online only to check GitHub for updates (can be turned off) and to fetch pictures from the sources you turn on. The only thing it sends is the topic you type.

## Development

```bash
npm install
npm run tauri dev                       # try it
./check.sh                              # every check, GitHub runs this same command
npm run tauri build -- --bundles deb    # package for Ubuntu
```

`random-wallpaper --shuffle` changes the pictures and exits without opening a window; this is what runs at login. `--download` only fetches new pictures when they are due.

Documents, in Vietnamese: [what the app must do](docs/REQUIREMENTS.md), [where the code is](docs/ARCHITECTURE.md), [code style](docs/CODE_STYLE.md), [testing](docs/TESTING.md), [releasing](docs/RELEASING.md), [changes](CHANGELOG.md). GitHub builds the Ubuntu and Windows packages when a tag is pushed.
