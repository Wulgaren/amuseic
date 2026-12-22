import QtQuick
import QtTest
import "../../qml/pages" as Pages
import "../../qml/singletons"

Item {
    id: host
    width: 1200
    height: 800

    Pages.LibraryPage {
        id: page
        width: host.width
        viewportHeight: host.height
    }

    TestCase {
        name: "LibraryAlbums"
        when: windowShown

        function albums(titles) {
            return [{ id: "library-albums", title: "Albums", kind: "lockup", tracks: [], items: titles.map((title, i) => ({ id: "l." + i, kind: "library-albums", title: title, subtitle: "Artist", route_path: "/library/albums/l." + i })) }]
        }
        function numbered(count) {
            return Array.from({ length: count }, (_, i) => "Album " + String(i).padStart(4, "0"))
        }
        function find(item, out) {
            for (const child of item.children) {
                if ("itemData" in child && "cardWidth" in child && child.visible && child.itemData.title) out.push(child)
                find(child, out)
            }
            return out
        }
        function cards() {
            return find(page, []).map(card => ({ title: card.itemData.title, at: card.mapToItem(page, 0, 0) }))
                .sort((a, b) => a.at.y - b.at.y || a.at.x - b.at.x)
        }
        function show(titles) {
            page.shelves = []
            page.currentPath = "/library/albums"
            page.sortKey = "default"
            page.sortAsc = true
            page.scrollY = 0
            page.shelves = albums(titles)
            wait(50)
        }

        function test_cards_follow_the_list_order() {
            show(["C", "A", "B"])
            compare(cards().map(c => c.title), ["C", "A", "B"])
        }
        function test_sorting_reorders_the_cards() {
            show(["C", "A", "B"])
            page.sortKey = "title"
            wait(50)
            compare(cards().map(c => c.title), ["A", "B", "C"])
        }
        function test_a_shorter_list_drops_the_extra_cards() {
            show(numbered(500))
            page.shelves = albums(["Only"])
            wait(50)
            compare(cards().map(c => c.title), ["Only"])
        }
        function test_scrolling_shows_later_albums_in_a_bounded_number_of_cards() {
            show(numbered(5000))
            verify(cards().length < 80, cards().length + " cards")
            page.scrollY = 20000
            wait(50)
            const seen = cards().filter(c => c.at.y > 20000 && c.at.y < 20800)
            verify(seen.length > 0)
            verify(Number(seen[0].title.slice(6)) > 100, seen[0].title)
        }
    }
}
