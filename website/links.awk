BEGIN {
    while ((getline path < inventory) > 0) files[path] = 1
    close(inventory)
}
/^@page / { page = substr($0, 7); next }
{
    attr = $1
    sub(/=.*/, "", attr)
    value = $0
    sub(/^[[:space:]]*(href|src|id)="/, "", value)
    sub(/"$/, "", value)
    if (attr == "id") ids[page, value] = 1
    else if (attr == "href" || attr == "src") links[page, value] = 1
}
function resolve(page, path,    parts, dirs, length_, count, i, result) {
    if (path ~ /^\/orgspec\//) sub(/^\/orgspec\//, "", path)
    else if (path ~ /^\//) return "!outside-site!"
    else {
        # The root alias serves the first chapter with <base href="./docs/">.
        if (page == "index.html") page = "docs/index.html"
        if (path == "") return page
        sub(/[^/]*$/, "", page)
        path = page path
    }
    if (path == "" || path ~ /\/$/) path = path "index.html"
    length_ = split(path, parts, "/")
    count = 0
    for (i = 1; i <= length_; i++) {
        if (parts[i] == "." || parts[i] == "") continue
        if (parts[i] == "..") {
            if (!count) return "!outside-site!"
            count--
        } else dirs[++count] = parts[i]
    }
    for (i = 1; i <= count; i++) result = result (i == 1 ? "" : "/") dirs[i]
    return result
}
END {
    for (key in links) {
        split(key, pair, SUBSEP)
        page = pair[1]; url = pair[2]
        if (url ~ /^[a-zA-Z][-+.a-zA-Z0-9]*:/ || url ~ /^\/\//) continue
        if (page == "index.html" && url == "./docs/") continue
        anchor = url
        if (!sub(/^[^#]*#/, "", anchor)) anchor = ""
        sub(/[?#].*/, "", url)
        target = resolve(page, url)
        if (!(target in files) || (anchor != "" && !((target, anchor) in ids))) {
            print page ": unresolved " pair[2] > "/dev/stderr"
            failed = 1
        }
    }
    exit failed
}
