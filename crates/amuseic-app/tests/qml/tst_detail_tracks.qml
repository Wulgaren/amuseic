import QtQuick
import QtTest
import "../../qml/pages" as Pages

Item {
    id: host
    width: 1200
    height: 800

    Pages.DetailPage {
        id: page
        width: host.width
        viewportHeight: host.height
    }

    SignalSpy { id: reorderSpy; target: page; signalName: "reorderPlaylistTrackRequested" }

    TestCase {
        name: "DetailTracks"
        when: windowShown

        function tracks(count, discs) {
            const out = []
            for (let i = 0; i < count; i++) {
                out.push({ id: "i." + i, title: "Song " + i, artist_name: "Artist", album_name: "Album", duration_ms: 1000, track_number: i + 1, disc_number: 1 + Math.floor(i * discs / count) })
            }
            return out
        }
        function find(item, match, out) {
            for (const child of item.children) {
                if (match(child)) out.push(child)
                find(child, match, out)
            }
            return out
        }
        function rows() {
            return find(page, c => "trackData" in c && "rowIndex" in c, [])
        }
        function rowY(index) {
            const row = rows().find(r => r.rowIndex === index)
            verify(row, "row " + index + " is rendered")
            return row.mapToItem(page, 0, 0).y
        }
        function show(kind, list) {
            page.tracks = []
            page.routeKind = kind
            page.resourceId = "p.test"
            page.canEdit = kind === "playlist"
            page.scrollY = 0
            page.tracks = list
            wait(50)
        }

        function test_playlist_rows_are_evenly_spaced() {
            show("playlist", tracks(300, 1))
            compare(page.isPlaylist, true)
            compare(rowY(1) - rowY(0), 58)
            compare(rowY(5) - rowY(0), 5 * 58)
        }

        function test_disc_headers_push_rows_down() {
            show("album", tracks(6, 2))
            compare(rowY(1) - rowY(0), 50)
            compare(rowY(3) - rowY(2), 50 + 44)
        }

        function test_work_and_lyrics_lines_push_rows_down() {
            const list = tracks(300, 1)
            for (const row of [0, 2, 3]) list[row].work_name = "Symphony No. 5"
            list[3].lyrics_snippet = "la la"
            show("album", list)
            compare(rowY(1) - rowY(0), 50 + 14)
            compare(rowY(2) - rowY(1), 50)
            compare(rowY(3) - rowY(2), 50 + 14)
            compare(rowY(4) - rowY(3), 50 + 28)
            const top = rowY(0)
            page.scrollY = top + 100 * 50
            wait(50)
            compare(rowY(100), top + 100 * 50 + 56)
        }

        function test_a_reaction_stays_with_its_track() {
            show("playlist", tracks(300, 1))
            const row = rows().find(r => r.rowIndex === 2)
            row.localReaction = "x"
            row.reactionPickerOpen = true
            page.scrollY = rowY(0) + 200 * 58
            wait(50)
            verify(row.rowIndex !== 2)
            compare(row.localReaction, "")
            compare(row.reactionPickerOpen, false)
        }

        function test_scrolling_shows_the_rows_at_that_position() {
            show("playlist", tracks(300, 1))
            const top = rowY(0)
            page.scrollY = top + 150 * 58
            wait(50)
            compare(rowY(150), top + 150 * 58)
            compare(rowY(160), top + 160 * 58)
        }

        function test_rows_away_from_the_viewport_cost_no_artwork() {
            show("playlist", tracks(300, 1))
            const artwork = find(page, c => "resolvedSourceUrl" in c && "lazyLoad" in c, []).length
            verify(artwork < 150, "created " + artwork + " artwork items")
        }

        function test_dragging_a_row_reorders_the_playlist() {
            show("playlist", tracks(20, 1))
            page.scrollY = rowY(0) - 100
            wait(50)
            page.y = -page.scrollY
            reorderSpy.clear()
            const row = rows().find(r => r.rowIndex === 1)
            const x = row.width - 130
            mousePress(row, x, 28)
            for (let step = 1; step <= 12; step++) mouseMove(row, x, 28 + step * 14.5, 10)
            mouseRelease(row, x, 28 + 174)
            page.y = 0
            compare(reorderSpy.count, 1)
            compare(reorderSpy.signalArguments[0][1], 1)
            compare(reorderSpy.signalArguments[0][2], 4)
        }

        function test_a_dragged_row_keeps_its_delegate_while_the_page_scrolls() {
            show("playlist", tracks(300, 1))
            const top = rowY(0)
            const row = rows().find(r => r.rowIndex === 3)
            const list = find(page, c => "dragFromIndex" in c, [])[0]
            list.dragFromIndex = 3
            page.scrollY = top + 200 * 58
            wait(50)
            compare(row.rowIndex, 3)
            const shown = rows().filter(r => r.rowIndex >= 0).map(r => r.rowIndex)
            for (let i = 200; i < 214; i++) verify(shown.indexOf(i) >= 0, "row " + i + " is rendered")
            compare(new Set(shown).size, shown.length)
            list.dragFromIndex = -1
            wait(50)
            verify(row.rowIndex !== 3)
        }
    }
}
