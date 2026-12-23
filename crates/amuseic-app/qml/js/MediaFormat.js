.pragma library

function highResArt(url) {
    if (!url || url.length === 0) return ""
    if (url.indexOf("/image/thumb/gen/") >= 0 || url.indexOf("signature=") >= 0 || url.indexOf("X-Amz-Signature=") >= 0) {
        return url
    }
    const qIdx = url.indexOf("?")
    const base = qIdx >= 0 ? url.slice(0, qIdx) : url
    const query = qIdx >= 0 ? url.slice(qIdx) : ""
    return base.replace(/\/\d+x\d+([^/]*)\.(\w+)$/, function (_, cropAndQual, ext) {
        const normalizedCrop = cropAndQual.replace(/^bf(?=-|$)/, "bb")
        return "/1200x1200" + normalizedCrop + "." + ext
    }) + query
}

function formatTime(ms) {
    const total = Math.max(0, Math.floor(ms / 1000))
    const m = Math.floor(total / 60)
    const s = total % 60
    return m + ":" + (s < 10 ? "0" : "") + s
}
