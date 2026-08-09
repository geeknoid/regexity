// The .NET differential oracle: reads a batch of cases on stdin and writes one
// result row per case, in the same protocol the Node and CPython drivers use.
//
// Two things here mirror the other drivers rather than following what .NET does
// naturally, because the point is to compare answers to the same question:
//
//   * The iteration rule. `Regex.Matches` reports an empty match butted against
//     the end of the previous match; the Rust `regex` rule that regexity follows
//     does not. Driving `Match(h, pos)` by hand reproduces the Rust rule exactly.
//   * Empty-match advance. Stepping one `char` would land between the halves of
//     a surrogate pair, where regexity advances by a whole character.
//
// Offsets are UTF-16 code units, as in JavaScript; the Rust side translates them
// to byte offsets and declines any cell whose offsets fall inside a character.

using System.Text.Json;
using System.Text.Json.Nodes;
using System.Text.RegularExpressions;

// A pattern that backtracks catastrophically must not hang the sweep. The cell
// is declined instead, exactly as an unsupported pattern is: no verdict is not
// the same as a wrong verdict.
var timeout = TimeSpan.FromSeconds(5);

var request = JsonNode.Parse(Console.In.ReadToEnd())!;
var haystacks = request["haystacks"]!.AsArray().Select(h => (string)h!).ToArray();

var output = new JsonArray();
foreach (var caseNode in request["cases"]!.AsArray())
{
    // `CultureInvariant` keeps case folding from depending on the machine's
    // locale -- without it a Turkish locale folds `I` to `ı` and the oracle
    // would disagree with regexity for reasons that have nothing to do with
    // either engine's regex semantics.
    var options = RegexOptions.CultureInvariant;
    if ((bool)caseNode!["ignoreCase"]!) options |= RegexOptions.IgnoreCase;
    if ((bool)caseNode["multiLine"]!) options |= RegexOptions.Multiline;
    if ((bool)caseNode["dotAll"]!) options |= RegexOptions.Singleline;

    Regex regex;
    try
    {
        regex = new Regex((string)caseNode["pattern"]!, options, timeout);
    }
    catch (ArgumentException)
    {
        // .NET does not support this pattern. Decline every cell for it.
        output.Add(new JsonArray(haystacks.Select(_ => (JsonNode?)null).ToArray()));
        continue;
    }

    var row = new JsonArray();
    foreach (var haystack in haystacks)
    {
        row.Add(Evaluate(regex, haystack));
    }
    output.Add(row);
}

Console.Out.Write(output.ToJsonString());

static JsonNode? Evaluate(Regex regex, string haystack)
{
    var spans = new JsonArray();
    Match? first = null;
    var pos = 0;
    var previousEnd = -1;

    try
    {
        while (pos <= haystack.Length)
        {
            var m = regex.Match(haystack, pos);
            if (!m.Success) break;
            first ??= m;

            var end = m.Index + m.Length;
            // Drop an empty match butted against the previous match's end, which
            // is the Rust iteration rule; .NET reports it.
            if (m.Length != 0 || m.Index != previousEnd)
            {
                spans.Add(new JsonArray(m.Index, end));
                previousEnd = end;
            }

            pos = m.Length == 0 ? m.Index + CharacterWidth(haystack, m.Index) : end;
        }
    }
    catch (RegexMatchTimeoutException)
    {
        return null;
    }

    JsonNode? captures = null;
    if (first is not null)
    {
        var groups = new JsonArray();
        foreach (var number in regex.GetGroupNumbers())
        {
            var g = first.Groups[number];
            groups.Add(g.Success ? new JsonArray(g.Index, g.Index + g.Length) : null);
        }
        captures = groups;
    }

    return new JsonObject
    {
        ["m"] = first is not null,
        ["f"] = first is null ? null : new JsonArray(first.Index, first.Index + first.Length),
        ["i"] = spans,
        ["c"] = captures,
    };
}

/// <summary>
/// The width in UTF-16 code units of the character starting at <paramref name="index"/>,
/// so an empty match advances by a whole character rather than half a surrogate pair.
/// </summary>
static int CharacterWidth(string haystack, int index)
{
    if (index + 1 < haystack.Length
        && char.IsHighSurrogate(haystack[index])
        && char.IsLowSurrogate(haystack[index + 1]))
    {
        return 2;
    }
    return 1;
}
