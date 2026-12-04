// Copyright 2026 karlmoriaty (https://github.com/karlmoriaty)
// SPDX-License-Identifier: Apache-2.0

using System.CommandLine;
using System.Text;
using System.Text.Json.Nodes;
using CmdOp.Core;
using CmdOp.Handlers;

namespace CmdOp;

static partial class CommandBuilder
{
    private const int DiffCellCap = 4_000_000; // 2000x2000 lines; DP memory ~16MB

    private sealed record DiffSection(string Name, List<string> Lines);
    private sealed record DiffChange(string Type, string Line);

    private static Command BuildDiffCommand(Option<bool> jsonOption)
    {
        var oldArg = new Argument<FileInfo>("old") { Description = "Original document (.docx, .xlsx, .pptx)" };
        var newArg = new Argument<FileInfo>("new") { Description = "Updated document of the same type" };
        var diffCommand = new Command("diff",
            "Compare two Office documents line by line. Sections follow the format: docx = one 'document' section, xlsx = sheets, pptx = slides. Exits 0 when identical, 1 when there are differences, 2 on error.");
        diffCommand.Add(oldArg);
        diffCommand.Add(newArg);
        diffCommand.Add(jsonOption);
        diffCommand.SetAction(result => { var json = result.GetValue(jsonOption); return SafeRun(() =>
        {
            var oldFile = result.GetValue(oldArg)!;
            var newFile = result.GetValue(newArg)!;
            using var oldHandler = DocumentHandlerFactory.Open(oldFile.FullName);
            using var newHandler = DocumentHandlerFactory.Open(newFile.FullName);

            var oldKind = DiffKind(oldHandler);
            var newKind = DiffKind(newHandler);
            if (oldKind != newKind)
                throw new CliException($"Cannot compare {oldKind} with {newKind}; both files must be the same document type.")
                {
                    Code = "format_mismatch",
                    Suggestion = "Pass two .docx, two .xlsx, or two .pptx files.",
                };

            var oldSections = DiffSections(oldHandler);
            var newSections = DiffSections(newHandler);
            var resultData = BuildDiffResult(oldKind, oldSections, newSections);

            if (json)
                Console.WriteLine(OutputFormatter.WrapEnvelope(resultData.ToJsonString(OutputFormatter.PublicJsonOptions)));
            else
                Console.WriteLine(RenderDiffText(oldKind, resultData));

            return resultData["identical"]?.GetValue<bool>() == true ? 0 : 1;
        }, json, errorExitCode: 2); });
        return diffCommand;
    }

    private static string DiffKind(IDocumentHandler handler) => handler switch
    {
        WordHandler => "docx",
        ExcelHandler => "xlsx",
        PowerPointHandler => "pptx",
        _ => "text",
    };

    /// <summary>
    /// Flatten a document into named, ordered line sections. Uses the same
    /// structured text view as `view ... text --json` so the diff agrees with
    /// what the user sees.
    /// </summary>
    private static List<DiffSection> DiffSections(IDocumentHandler handler)
    {
        var sections = new List<DiffSection>();
        if (handler is WordHandler)
        {
            var j = handler.ViewAsTextJson() as JsonObject;
            var lines = new List<string>();
            foreach (var node in (j?["elements"] as JsonArray) ?? new JsonArray())
            {
                if (node is not JsonObject el) continue;
                var text = el["text"]?.GetValue<string>();
                if (!string.IsNullOrEmpty(text)) lines.Add(text);
            }
            sections.Add(new DiffSection("document", lines));
            return sections;
        }

        if (handler is ExcelHandler)
        {
            var j = handler.ViewAsTextJson() as JsonObject;
            foreach (var node in (j?["sheets"] as JsonArray) ?? new JsonArray())
            {
                if (node is not JsonObject sheet) continue;
                var name = sheet["name"]?.GetValue<string>() ?? "sheet";
                var lines = new List<string>();
                foreach (var rowNode in (sheet["rows"] as JsonArray) ?? new JsonArray())
                {
                    if (rowNode is not JsonObject row) continue;
                    var rowNum = row["row"]?.GetValue<int>() ?? 0;
                    var cells = new StringBuilder();
                    if (row["cells"] is JsonObject cellObj)
                    {
                        foreach (var (cellRef, cellVal) in cellObj
                                     .OrderBy(kv => ColumnIndex(kv.Key)))
                        {
                            if (cells.Length > 0) cells.Append('\t');
                            cells.Append(ColumnName(cellRef)).Append('=').Append(cellVal?.GetValue<string>() ?? "");
                        }
                    }
                    if (cells.Length > 0) lines.Add($"{rowNum}: {cells}");
                }
                sections.Add(new DiffSection(name, lines));
            }
            return sections;
        }

        if (handler is PowerPointHandler)
        {
            var j = handler.ViewAsTextJson() as JsonObject;
            foreach (var node in (j?["slides"] as JsonArray) ?? new JsonArray())
            {
                if (node is not JsonObject slide) continue;
                var index = slide["index"]?.GetValue<int>() ?? (sections.Count + 1);
                var lines = new List<string>();
                foreach (var textNode in (slide["texts"] as JsonArray) ?? new JsonArray())
                {
                    var text = textNode?.GetValue<string>();
                    if (string.IsNullOrEmpty(text)) continue;
                    lines.AddRange(text.Replace("\r\n", "\n").Split('\n').Where(l => l.Length > 0));
                }
                sections.Add(new DiffSection($"slide {index}", lines));
            }
            return sections;
        }

        // Plugin-backed formats: fall back to their plain-text view as one section.
        var raw = handler.ViewAsText() ?? "";
        sections.Add(new DiffSection("content",
            raw.Replace("\r\n", "\n").Split('\n').Where(l => l.Length > 0).ToList()));
        return sections;
    }

    private static JsonObject BuildDiffResult(string kind, List<DiffSection> oldSections, List<DiffSection> newSections)
    {
        var added = 0;
        var removed = 0;
        var sectionsArray = new JsonArray();

        var newByName = new Dictionary<string, int>(StringComparer.Ordinal);
        for (var i = 0; i < newSections.Count; i++) newByName[newSections[i].Name] = i;

        var emitted = new HashSet<int>();
        foreach (var oldSection in oldSections)
        {
            if (newByName.TryGetValue(oldSection.Name, out var ni))
            {
                emitted.Add(ni);
                var (changes, simplified) = DiffLines(oldSection.Lines, newSections[ni].Lines);
                var secAdded = changes.Count(c => c.Type == "added");
                var secRemoved = changes.Count(c => c.Type == "removed");
                added += secAdded;
                removed += secRemoved;
                var obj = SectionObject(oldSection.Name,
                    changes.Count == 0 ? "identical" : "changed", secAdded, secRemoved, changes);
                if (simplified) obj["simplified"] = true;
                sectionsArray.Add((JsonNode)obj);
            }
            else
            {
                removed += oldSection.Lines.Count;
                sectionsArray.Add((JsonNode)SectionObject(oldSection.Name, "only_old", 0, oldSection.Lines.Count,
                    oldSection.Lines.Select(l => new DiffChange("removed", l)).ToList()));
            }
        }
        for (var i = 0; i < newSections.Count; i++)
        {
            if (emitted.Contains(i)) continue;
            added += newSections[i].Lines.Count;
            sectionsArray.Add((JsonNode)SectionObject(newSections[i].Name, "only_new", newSections[i].Lines.Count, 0,
                newSections[i].Lines.Select(l => new DiffChange("added", l)).ToList()));
        }

        return new JsonObject
        {
            ["format"] = kind,
            ["identical"] = added == 0 && removed == 0,
            ["added"] = added,
            ["removed"] = removed,
            ["sections"] = sectionsArray,
        };
    }

    private static JsonObject SectionObject(string name, string status, int added, int removed, List<DiffChange> changes)
    {
        var changesArray = new JsonArray();
        foreach (var c in changes)
            changesArray.Add((JsonNode)new JsonObject { ["type"] = c.Type, ["line"] = c.Line });
        return new JsonObject
        {
            ["name"] = name,
            ["status"] = status,
            ["added"] = added,
            ["removed"] = removed,
            ["changes"] = changesArray,
        };
    }

    /// <summary>
    /// Line-level LCS diff. Common prefix/suffix are trimmed first; the DP
    /// table is capped to keep memory bounded on pathological inputs, in which
    /// case the middle is reported as a full replace (still a valid diff, just
    /// not minimal).
    /// </summary>
    private static (List<DiffChange> Changes, bool Simplified) DiffLines(List<string> a, List<string> b)
    {
        var prefix = 0;
        while (prefix < a.Count && prefix < b.Count && a[prefix] == b[prefix]) prefix++;
        var endA = a.Count;
        var endB = b.Count;
        while (endA > prefix && endB > prefix && a[endA - 1] == b[endB - 1]) { endA--; endB--; }

        var n = endA - prefix;
        var m = endB - prefix;
        var changes = new List<DiffChange>();
        if (n == 0)
        {
            for (var j = prefix; j < endB; j++) changes.Add(new DiffChange("added", b[j]));
            return (changes, false);
        }
        if (m == 0)
        {
            for (var i = prefix; i < endA; i++) changes.Add(new DiffChange("removed", a[i]));
            return (changes, false);
        }

        if ((long)n * m > DiffCellCap)
        {
            for (var i = prefix; i < endA; i++) changes.Add(new DiffChange("removed", a[i]));
            for (var j = prefix; j < endB; j++) changes.Add(new DiffChange("added", b[j]));
            return (changes, true);
        }

        var dp = new int[n + 1, m + 1];
        for (var i = n - 1; i >= 0; i--)
            for (var j = m - 1; j >= 0; j--)
                dp[i, j] = a[prefix + i] == b[prefix + j]
                    ? dp[i + 1, j + 1] + 1
                    : Math.Max(dp[i + 1, j], dp[i, j + 1]);

        var x = 0;
        var y = 0;
        while (x < n && y < m)
        {
            if (a[prefix + x] == b[prefix + y]) { x++; y++; }
            else if (dp[x + 1, y] >= dp[x, y + 1]) changes.Add(new DiffChange("removed", a[prefix + x++]));
            else changes.Add(new DiffChange("added", b[prefix + y++]));
        }
        while (x < n) changes.Add(new DiffChange("removed", a[prefix + x++]));
        while (y < m) changes.Add(new DiffChange("added", b[prefix + y++]));
        return (changes, false);
    }

    private static string RenderDiffText(string kind, JsonObject result)
    {
        var sb = new StringBuilder();
        var added = result["added"]?.GetValue<int>() ?? 0;
        var removed = result["removed"]?.GetValue<int>() ?? 0;
        if (added == 0 && removed == 0)
        {
            sb.AppendLine($"{kind}: identical");
            return sb.ToString().TrimEnd('\r', '\n');
        }
        sb.AppendLine($"{kind}: {added} added, {removed} removed");
        foreach (var node in (result["sections"] as JsonArray) ?? new JsonArray())
        {
            if (node is not JsonObject section) continue;
            var status = section["status"]?.GetValue<string>() ?? "";
            if (status == "identical") continue;
            sb.AppendLine($"{section["name"]?.GetValue<string>()} ({status})");
            foreach (var changeNode in (section["changes"] as JsonArray) ?? new JsonArray())
            {
                if (changeNode is not JsonObject change) continue;
                var marker = change["type"]?.GetValue<string>() == "added" ? "+" : "-";
                sb.Append("  ").Append(marker).Append(' ')
                  .AppendLine(change["line"]?.GetValue<string>() ?? "");
            }
            if (section["simplified"]?.GetValue<bool>() == true)
                sb.AppendLine("  [diff simplified: section too large for minimal comparison]");
        }
        return sb.ToString().TrimEnd('\r', '\n');
    }

    private static string ColumnName(string cellRef) =>
        new string(cellRef.TakeWhile(char.IsLetter).ToArray());

    private static int ColumnIndex(string cellRef)
    {
        var idx = 0;
        foreach (var ch in cellRef)
        {
            if (!char.IsLetter(ch)) break;
            idx = idx * 26 + (char.ToUpperInvariant(ch) - 'A' + 1);
        }
        return idx;
    }
}
