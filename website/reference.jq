def code: "`" + tostring + "`";
def listing($title; $values):
  if $values | length == 0 then empty else
    "", "## \($title)", "", ($values[] | "- " + (.name | code) + (if .summary then " — " + .summary else "" end))
  end;
def source: "", "[Read the YAML source](\($filename)).";
def list: map(code) | join(", ");
def mdcell: tostring | gsub("\\|"; "\\|") | gsub("[\r\n]+"; " ");

if $kind == "domain" then
  "# \(.domain)", "", .summary, source,
  listing("Entities"; .entities), listing("Types"; .types), listing("Commands"; .commands),
  listing("Events"; .events), listing("Views"; .views), listing("Errors"; .errors)
elif $kind == "type" then
  "# \(.type)", "", .summary, "", "Extends " + (.extends | list) + ".", source,
  listing("Kinds"; (.kinds // {} | to_entries | map({name:.key, summary:.value.summary}))),
  listing("Rules"; [.rules[]? | {name:.id, summary}]),
  listing("KPIs"; [.kpis[]? | {name:.id, summary}])
elif $kind == "example" then
  "# \(.organization)", "", .summary, "",
  "This invented design uses " + ((.type | if type == "array" then . else [.] end) |
    map(if . == "base" then code else "[\(.)](../types/\(.).md)" end) | join(", ")) + ".", source,
  "", "## Parts", "", "| Part | Block | Kind |", "|:---|:---|:---|",
  (.parts | to_entries[] | "| \(.key | code) | \(.value.block | code) | \(.value.kind // "" | mdcell) |"),
  "", "## Links", "", "| From | Link | To |", "|:---|:---|:---|",
  (.links[]? | "| \(.from | code) | \(.carries | code) | \(.to | code) |")
elif $kind == "kpi" then
  "", "[Read the catalogue YAML](catalogue.yaml).", "",
  (.kpis | group_by(.block)[] |
    "## \(.[0].block)", "", (.[] |
      "### \(.id)", "", .summary, "", .how, "",
      "- Measures \(.measures) over \(.over | code), in \(.unit).",
      "- Direction: \(.direction). Status: \(.status). Gate: \(.gate).",
      (if (.postures | length)>0 then "- Per posture: " + (.postures|to_entries|map("\(.key) — \(.value)")|join(", ")) + "." else empty end),
      (if (.reads | length)>0 then "- Reads " + (.reads|list) + "." else empty end), ""))
else error("Unknown reference type " + $kind) end
