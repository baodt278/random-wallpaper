// GNOME 50 luôn lấy ảnh nền làm mờ để làm màn hình khoá và bỏ qua
// org.gnome.desktop.screensaver. Tiện ích này vẽ đúng ảnh ghi trong khoá đó.

import GDesktopEnums from 'gi://GDesktopEnums';
import Gio from 'gi://Gio';
import Meta from 'gi://Meta';

import {Extension, InjectionManager} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import {UnlockDialog} from 'resource:///org/gnome/shell/ui/unlockDialog.js';

// Tối đi một chút để đồng hồ màu trắng đọc được trên ảnh sáng.
const BRIGHTNESS = 0.8;

export default class RandomWallpaperLock extends Extension {
    enable() {
        const settings = new Gio.Settings({schema_id: 'org.gnome.desktop.screensaver'});
        this._injections = new InjectionManager();
        this._injections.overrideMethod(UnlockDialog.prototype, '_createBackground', original =>
            function (monitorIndex) {
                const file = Gio.File.new_for_uri(settings.get_string('picture-uri'));
                // Ảnh đã bị xoá thì để GNOME vẽ như bình thường.
                if (!file.query_exists(null)) {
                    original.call(this, monitorIndex);
                    return;
                }
                const {x, y, width, height} = Main.layoutManager.monitors[monitorIndex];
                const background = new Meta.Background({meta_display: global.display});
                background.set_file(file, GDesktopEnums.BackgroundStyle.ZOOM);
                const actor = new Meta.BackgroundActor({
                    meta_display: global.display,
                    monitor: monitorIndex,
                    x, y, width, height,
                });
                actor.content.set({
                    background,
                    vignette: true,
                    vignette_sharpness: 0,
                    brightness: BRIGHTNESS,
                });
                this._backgroundGroup.add_child(actor);
            });
    }

    // Phải chạy cả ở chế độ "unlock-dialog", vì chính lúc đó màn hình khoá được vẽ.
    disable() {
        this._injections.clear();
        this._injections = null;
    }
}
