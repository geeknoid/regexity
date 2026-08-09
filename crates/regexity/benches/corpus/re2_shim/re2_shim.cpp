#include "re2_shim.h"

#include <re2/re2.h>

#include <algorithm>
#include <climits>
#include <cstring>
#include <vector>

void* re2_compile(const char* pattern, size_t pattern_len, int case_insensitive, int latin1) {
    try {
        if (pattern == nullptr && pattern_len > 0) {
            return nullptr;
        }
        RE2::Options options;
        options.set_encoding(latin1 ? RE2::Options::EncodingLatin1 : RE2::Options::EncodingUTF8);
        options.set_case_sensitive(!case_insensitive);
        options.set_log_errors(false);
        return new RE2(absl::string_view(pattern, pattern_len), options);
    } catch (...) {
        return nullptr;
    }
}

int re2_ok(void* handle) {
    try {
        if (handle == nullptr) {
            return 0;
        }
        return static_cast<RE2*>(handle)->ok() ? 1 : 0;
    } catch (...) {
        return 0;
    }
}

size_t re2_error(void* handle, char* buf, size_t buf_len) {
    try {
        if (handle == nullptr) {
            return 0;
        }
        const std::string& err = static_cast<RE2*>(handle)->error();
        if (buf != nullptr && buf_len > 0) {
            std::memcpy(buf, err.data(), std::min(buf_len, err.size()));
        }
        return err.size();
    } catch (...) {
        return 0;
    }
}

int re2_num_groups(void* handle) {
    try {
        if (handle == nullptr) {
            return 0;
        }
        return static_cast<RE2*>(handle)->NumberOfCapturingGroups();
    } catch (...) {
        return 0;
    }
}

void re2_free(void* handle) {
    try {
        delete static_cast<RE2*>(handle);
    } catch (...) {
    }
}

int re2_match_at(
    void* handle,
    const char* text,
    size_t text_len,
    size_t start_pos,
    long long* out_starts,
    long long* out_ends,
    size_t n
) {
    try {
        if (handle == nullptr || start_pos > text_len) {
            return 0;
        }
        if (text == nullptr && text_len > 0) {
            return 0;
        }
        if (n > static_cast<size_t>(INT_MAX)) {
            return 0;
        }
        if (n > 0 && (out_starts == nullptr || out_ends == nullptr)) {
            return 0;
        }
        const RE2* re = static_cast<RE2*>(handle);
        absl::string_view text_view(text, text_len);
        std::vector<absl::string_view> submatch(n);
        if (!re->Match(text_view, start_pos, text_len, RE2::UNANCHORED, submatch.data(), static_cast<int>(n))) {
            return 0;
        }
        for (size_t i = 0; i < n; i++) {
            if (submatch[i].data() == nullptr) {
                out_starts[i] = -1;
                out_ends[i] = -1;
            } else {
                out_starts[i] = submatch[i].data() - text;
                out_ends[i] = out_starts[i] + static_cast<long long>(submatch[i].size());
            }
        }
        return 1;
    } catch (...) {
        return 0;
    }
}
