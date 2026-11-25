pragma Singleton
import QtQuick

QtObject {
    property var bridge: null
    readonly property int revision: bridge ? bridge.i18n_revision : 0

    function t(key, vars) {
        const _rev = revision
        if (!bridge) return key
        return bridge.translate(key, vars ? JSON.stringify(vars) : "")
    }

    function plural(baseKey, count, vars) {
        const _rev = revision
        if (!bridge) return baseKey
        return bridge.plural(baseKey, count, vars ? JSON.stringify(vars) : "")
    }

    function availableLanguages() {
        const _rev = revision
        const list = [{ value: "auto", label: t("Amuseic.Settings.General.LanguageAuto") }]
        if (!bridge || typeof bridge.available_languages_json !== "function") return list
        try {
            const parsed = JSON.parse(bridge.available_languages_json())
            if (Array.isArray(parsed)) {
                for (let i = 0; i < parsed.length; i++) {
                    list.push(parsed[i])
                }
            }
        } catch (e) {}
        return list
    }
}
