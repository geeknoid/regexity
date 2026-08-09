// The `Java` dialect's differential oracle: `java.util.regex` itself.
//
// Run as `java Oracle.java` through the single-file source launcher, so there is
// no build step, no artefact to keep fresh and no build tool in the loop -- the
// opposite trade to `oracles/dotnet/`, which needs a project because `dotnet` has
// no equivalent of `node -e`. Compiling the source on every run costs about a
// second, which is the same order as the .NET oracle's cached-assembly launch
// and is paid once per test run, not once per case.
//
// Reads the request object on stdin and writes one JSON line on stdout:
// one row per case, one cell per haystack, `null` for a pattern this engine
// declines. Offsets are UTF-16 code units, which is what `String` indexes in;
// the Rust side translates them.
//
// The JSON is parsed and written by hand. Adding Jackson or Gson would mean a
// build tool and a dependency cache in a repository whose other two oracles are
// a command-line string, and the grammar this protocol uses is a few hundred
// bytes of it.

import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.regex.Matcher;
import java.util.regex.Pattern;
import java.util.regex.PatternSyntaxException;

public final class Oracle {

    public static void main(String[] args) throws Exception {
        String input = readAll(System.in);
        Map<String, Object> req = asObject(new Json(input).value());

        List<Object> cases = asArray(req.get("cases"));
        List<Object> rawHaystacks = asArray(req.get("haystacks"));
        List<String> haystacks = new ArrayList<>();
        for (Object h : rawHaystacks) {
            haystacks.add((String) h);
        }

        StringBuilder out = new StringBuilder();
        out.append('[');
        for (int i = 0; i < cases.size(); i++) {
            if (i > 0) {
                out.append(',');
            }
            out.append(row(asObject(cases.get(i)), haystacks));
        }
        out.append(']');
        System.out.println(out);
    }

    /** One case against every haystack, or a row of nulls if the pattern is declined. */
    private static String row(Map<String, Object> c, List<String> haystacks) {
        int flags = 0;
        if (Boolean.TRUE.equals(c.get("ignoreCase"))) {
            // `CASE_INSENSITIVE` alone folds ASCII only, which is the ASCII-only
            // `\w`/`\b` default the `Java` dialect models -- but folding is a
            // separate switch from classification in `java.util.regex`, and the
            // dialect does fold non-ASCII. `UNICODE_CASE` is the half that says
            // so, and it does not touch what `\w` means.
            flags |= Pattern.CASE_INSENSITIVE | Pattern.UNICODE_CASE;
        }
        if (Boolean.TRUE.equals(c.get("multiLine"))) {
            flags |= Pattern.MULTILINE;
        }
        if (Boolean.TRUE.equals(c.get("dotAll"))) {
            flags |= Pattern.DOTALL;
        }

        Pattern p;
        try {
            p = Pattern.compile((String) c.get("pattern"), flags);
        } catch (IllegalArgumentException e) {
            // `PatternSyntaxException` is one of these; so is the
            // `UnsupportedOperationException`-adjacent complaint Java raises for
            // an unsupported flag combination. Both mean "declined".
            StringBuilder nulls = new StringBuilder("[");
            for (int i = 0; i < haystacks.size(); i++) {
                nulls.append(i > 0 ? ",null" : "null");
            }
            return nulls.append(']').toString();
        }

        StringBuilder row = new StringBuilder("[");
        for (int i = 0; i < haystacks.size(); i++) {
            if (i > 0) {
                row.append(',');
            }
            String h = haystacks.get(i);
            row.append(cell(p, h));
        }
        return row.append(']').toString();
    }

    /** The `is_match` / `find` / `find_iter` / `captures` quadruple for one haystack. */
    private static String cell(Pattern p, String h) {
        Matcher m = p.matcher(h);
        boolean found = m.find();

        StringBuilder sb = new StringBuilder();
        sb.append("{\"m\":").append(found);
        sb.append(",\"f\":");
        if (found) {
            sb.append('[').append(m.start()).append(',').append(m.end()).append(']');
        } else {
            sb.append("null");
        }

        sb.append(",\"i\":").append(rustIter(p, h));

        sb.append(",\"c\":");
        if (!found) {
            sb.append("null");
        } else {
            sb.append('[');
            for (int g = 0; g <= m.groupCount(); g++) {
                if (g > 0) {
                    sb.append(',');
                }
                if (m.start(g) < 0) {
                    sb.append("null");
                } else {
                    sb.append('[').append(m.start(g)).append(',').append(m.end(g)).append(']');
                }
            }
            sb.append(']');
        }
        return sb.append('}').toString();
    }

    /**
     * Scan under the Rust `regex` iteration rule that regexity follows.
     *
     * `Matcher.find()` cannot be filtered into it: after an empty match it
     * advances by one code unit, so it reports spans inside a surrogate pair
     * that regexity -- which advances by a whole character -- never produces.
     * Driving `find(pos)` by hand reproduces the rule, exactly as the Node and
     * CPython drivers do.
     */
    private static String rustIter(Pattern p, String h) {
        StringBuilder sb = new StringBuilder("[");
        Matcher m = p.matcher(h);
        int pos = 0;
        int lastEnd = -1;
        boolean first = true;
        while (pos <= h.length()) {
            if (!m.find(pos)) {
                break;
            }
            int s = m.start();
            int e = m.end();
            if (s != e || e != lastEnd) {
                if (!first) {
                    sb.append(',');
                }
                sb.append('[').append(s).append(',').append(e).append(']');
                first = false;
                lastEnd = e;
            }
            if (s == e) {
                // Advance a whole code point, not a code unit -- an empty match
                // at the very end has none, so it advances past the end and the
                // scan stops.
                pos = s + (s < h.length() ? Character.charCount(h.codePointAt(s)) : 1);
            } else {
                pos = e;
            }
        }
        return sb.append(']').toString();
    }

    private static String readAll(InputStream in) throws Exception {
        ByteArrayOutputStream buf = new ByteArrayOutputStream();
        byte[] chunk = new byte[8192];
        int n;
        while ((n = in.read(chunk)) > 0) {
            buf.write(chunk, 0, n);
        }
        return new String(buf.toByteArray(), StandardCharsets.UTF_8);
    }

    @SuppressWarnings("unchecked")
    private static Map<String, Object> asObject(Object v) {
        return (Map<String, Object>) v;
    }

    @SuppressWarnings("unchecked")
    private static List<Object> asArray(Object v) {
        return (List<Object>) v;
    }

    /** A recursive-descent reader for the subset of JSON this protocol uses. */
    private static final class Json {
        private final String src;
        private int at;

        Json(String src) {
            this.src = src;
        }

        Object value() {
            skipSpace();
            char c = src.charAt(at);
            switch (c) {
                case '{':
                    return object();
                case '[':
                    return array();
                case '"':
                    return string();
                case 't':
                    at += 4;
                    return Boolean.TRUE;
                case 'f':
                    at += 5;
                    return Boolean.FALSE;
                case 'n':
                    at += 4;
                    return null;
                default:
                    return number();
            }
        }

        private Map<String, Object> object() {
            Map<String, Object> out = new LinkedHashMap<>();
            at++; // '{'
            skipSpace();
            if (src.charAt(at) == '}') {
                at++;
                return out;
            }
            while (true) {
                skipSpace();
                String key = string();
                skipSpace();
                at++; // ':'
                out.put(key, value());
                skipSpace();
                char c = src.charAt(at++);
                if (c == '}') {
                    return out;
                }
                if (c != ',') {
                    throw new IllegalStateException("expected ',' or '}' at " + (at - 1));
                }
            }
        }

        private List<Object> array() {
            List<Object> out = new ArrayList<>();
            at++; // '['
            skipSpace();
            if (src.charAt(at) == ']') {
                at++;
                return out;
            }
            while (true) {
                out.add(value());
                skipSpace();
                char c = src.charAt(at++);
                if (c == ']') {
                    return out;
                }
                if (c != ',') {
                    throw new IllegalStateException("expected ',' or ']' at " + (at - 1));
                }
            }
        }

        private String string() {
            StringBuilder sb = new StringBuilder();
            at++; // opening quote
            while (true) {
                char c = src.charAt(at++);
                if (c == '"') {
                    return sb.toString();
                }
                if (c != '\\') {
                    sb.append(c);
                    continue;
                }
                char esc = src.charAt(at++);
                switch (esc) {
                    case 'n' -> sb.append('\n');
                    case 't' -> sb.append('\t');
                    case 'r' -> sb.append('\r');
                    case 'b' -> sb.append('\b');
                    case 'f' -> sb.append('\f');
                    case 'u' -> {
                        sb.append((char) Integer.parseInt(src.substring(at, at + 4), 16));
                        at += 4;
                    }
                    // `"`, `\` and `/` stand for themselves.
                    default -> sb.append(esc);
                }
            }
        }

        private Double number() {
            int start = at;
            while (at < src.length() && "-+.eE0123456789".indexOf(src.charAt(at)) >= 0) {
                at++;
            }
            return Double.valueOf(src.substring(start, at));
        }

        private void skipSpace() {
            while (at < src.length() && Character.isWhitespace(src.charAt(at))) {
                at++;
            }
        }
    }
}
