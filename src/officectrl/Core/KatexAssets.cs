// Copyright 2026 OfficeCTRL (https://github.com/karlmoriaty/OfficeCTRL)
// SPDX-License-Identifier: Apache-2.0

namespace OfficeCtrl.Core;

/// <summary>
/// Single source of truth for KaTeX asset URLs in generated HTML.
/// Mirrors the mermaid sourcing policy (see <c>MermaidImageRenderer</c>):
/// jsDelivr's npm mirror as the only source. The project used to front it with
/// a self-hosted mirror; that host is gone, and one CDN with an immutable
/// versioned prefix (js + css + fonts/ under the same base, so the css's
/// relative <c>url(fonts/…)</c> references resolve) is enough.
///
/// Unlike mermaid there is no local file cache: mermaid.js is executed by
/// the CLI's own headless browser against a throwaway file, while these URLs
/// are baked into preview HTML that users keep and open elsewhere — a
/// <c>file://~/.officectrl/…</c> reference would break the moment the HTML
/// leaves the machine. Load robustness comes from the onerror degradation
/// path plus the screenshot path's --virtual-time-budget/--timeout caps.
/// </summary>
internal static class KatexAssets
{
    public const string Version = "0.16.11";

    private const string CdnBase = "https://cdn.jsdelivr.net/npm/katex@" + Version + "/dist";

    public static string CssUrl => CdnBase + "/katex.min.css";
    public static string JsUrl => CdnBase + "/katex.min.js";
    // Retained for the PPTX preview template, which has a dedicated "CDN retry"
    // slot in its loader script. With the mirror gone the retry points at the
    // same URL — it only ever fires when the CDN request already failed.
    public static string CdnCssUrl => CssUrl;
    public static string CdnJsUrl => JsUrl;

    // The retry / final-fallback chain used to live in onload="" / onerror=""
    // attributes on the two tags. The preview pages now ship a
    // Content-Security-Policy that refuses inline handler attributes (see
    // PreviewCsp), so the chain is attached by a nonced script instead. It
    // listens in the capture phase on the document and is emitted BEFORE the
    // tags, so an error that fires immediately (cached failure) cannot slip
    // past it. The tags themselves stay parser-inserted — the deferred script
    // must still run before DOMContentLoaded, which the renderers' init code
    // relies on.
    private const string CssId = "ocli-katex-css";
    private const string JsId = "ocli-katex-js";

    /// <summary>
    /// The &lt;link&gt; + &lt;script&gt; pair that loads KaTeX.
    /// <paramref name="finalFallbackJs"/> runs when the stylesheet or the script
    /// never arrives (offline, blocked CDN), degrading formulas to plain text.
    /// </summary>
    public static string HeadTags(string finalFallbackJs) =>
        $"<script{PreviewCsp.NonceAttr}>(function(){{"
        + "document.addEventListener('load',function(e){var t=e.target;"
        + $"if(t&&t.id==='{CssId}')t.media='all';}},true);"
        + "document.addEventListener('error',function(e){var t=e.target;if(!t)return;"
        + $"if(t.id==='{CssId}'){{t.remove()}}"
        + $"else if(t.id==='{JsId}'){{" + finalFallbackJs + "}}"
        + "},true);})();</script>\n"
        + $"<link id=\"{CssId}\" rel=\"stylesheet\" href=\"{CssUrl}\" media=\"print\">\n"
        + $"<script id=\"{JsId}\" defer src=\"{JsUrl}\"{PreviewCsp.NonceAttr}></script>";
}
