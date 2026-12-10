import QtQuick
import QtTest
import "../qml/singletons"

TestCase {
    name: "SearchScope"
    property string savedSettings: "{}"
    function load_settings_json() { return savedSettings }
    function save_settings_json(json) { savedSettings = json }
    function test_remembers_search_scope() {
        Theme.loadFromBridge(this)
        for (const scope of ["library", "apple_music"]) {
            Theme.searchScope = scope
            wait(0)
            compare(JSON.parse(savedSettings).searchScope, scope)
            Theme.searchScope = scope === "library" ? "apple_music" : "library"
            Theme.loadFromBridge(this)
            compare(Theme.searchScope, scope)
        }
    }
}
