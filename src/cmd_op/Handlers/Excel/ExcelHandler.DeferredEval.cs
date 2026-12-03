// Copyright 2026 cmd_op (https://github.com/karlmoriaty/office-command-operate)
// SPDX-License-Identifier: Apache-2.0

using DocumentFormat.OpenXml.Packaging;
using DocumentFormat.OpenXml.Spreadsheet;

namespace CmdOp.Handlers;

public partial class ExcelHandler
{
    // ===== Batch-scoped deferral of per-write formula evaluation =====
    //
    // Every single-cell formula write used to evaluate immediately with its OWN
    // FormulaEvaluator, and each of those rebuilt the sheet's cell index on
    // first reference resolution (a full sheetData scan). Over an N-item batch
    // that is O(N^2): 10k formula writes measured 41.6s on a warm resident,
    // versus 0.5s for the same 10k cells through the save-time sweep, which
    // already shares one FormulaEvalSession per persist.
    //
    // Batches therefore defer: the formula + fullCalcOnLoad are still written
    // per item, but evaluation is queued and replayed ONCE at batch end with a
    // single shared session (so the index is built once per sheet and memoized
    // results survive sheet hops). Single commands keep the old immediate-eval
    // behavior — this scope only opens inside ApplyBatchItems.
    //
    // Correctness contract:
    //   • Last write wins: queued refs are de-duplicated and re-checked at
    //     flush; a cell later overwritten with a literal (CellFormula == null)
    //     or pruned is skipped, so a stale queue entry can never clobber it.
    //   • Same ordering semantics as before: a formula referencing data written
    //     LATER in the same batch still evaluates against the earlier state;
    //     the persist-time RefreshStaleFormulaCaches sweep reconciles it.
    //   • Array/spill anchors are skipped — their <v> region belongs to Excel.
    //   • Flush is best-effort: a throw leaves caches empty (fullCalcOnLoad is
    //     already stamped, Get evaluates on demand, and the save sweep refills).

    private int _deferFormulaEvalDepth;
    private List<(WorksheetPart Part, string CellRef)> _deferredFormulaCells = new();

    internal bool DeferFormulaEval => _deferFormulaEvalDepth > 0;

    /// <summary>
    /// Open a deferral scope. The outermost dispose evaluates every queued
    /// formula cell once and fills its cache; nested scopes just count.
    /// </summary>
    internal IDisposable BeginDeferredFormulaEval()
    {
        _deferFormulaEvalDepth++;
        return new DeferredEvalScope(this);
    }

    private sealed class DeferredEvalScope : IDisposable
    {
        private readonly ExcelHandler _owner;
        private bool _disposed;

        internal DeferredEvalScope(ExcelHandler owner) => _owner = owner;

        public void Dispose()
        {
            if (_disposed) return;
            _disposed = true;
            if (--_owner._deferFormulaEvalDepth == 0)
                _owner.FlushDeferredFormulaEval();
        }
    }

    /// <summary>Queue a just-written formula cell for the batch-end replay.</summary>
    internal void DeferFormulaCellEval(WorksheetPart part, string cellRef)
        => _deferredFormulaCells.Add((part, cellRef));

    private void FlushDeferredFormulaEval()
    {
        if (_deferredFormulaCells.Count == 0) return;
        // Swap the queue out first so anything written during the flush (nothing
        // should be) or a re-entrant call cannot observe or append to it.
        var pending = _deferredFormulaCells;
        _deferredFormulaCells = new List<(WorksheetPart Part, string CellRef)>();
        try
        {
            var session = new Core.FormulaEvalSession();
            var byPart = new Dictionary<WorksheetPart, List<string>>();
            foreach (var (part, cellRef) in pending)
            {
                if (!byPart.TryGetValue(part, out var refs))
                    byPart[part] = refs = new List<string>();
                refs.Add(cellRef);
            }
            var sheetNames = new Dictionary<WorksheetPart, string>();
            foreach (var (name, part) in GetWorksheets())
                sheetNames[part] = name;
            foreach (var (part, refs) in byPart)
            {
                var sheetData = GetSheet(part).GetFirstChild<SheetData>();
                if (sheetData == null) continue;
                sheetNames.TryGetValue(part, out var sheetName);
                // One evaluator (and one lazily-built cell index) per sheet for
                // the whole queue; the shared session memoizes formula-cell
                // results across sheets.
                var evaluator = new Core.FormulaEvaluator(sheetData, _doc.WorkbookPart, session, sheetName ?? "");
                var seen = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
                foreach (var cellRef in refs)
                {
                    if (!seen.Add(cellRef)) continue; // last write wins, one eval per cell
                    var cell = evaluator.FindCell(cellRef);
                    if (cell?.CellFormula == null) continue; // overwritten by a literal or pruned
                    if (cell.CellFormula.FormulaType?.Value == CellFormulaValues.Array) continue; // spill region owned by Excel
                    var formula = Core.SharedFormulaResolver.ResolveText(cell, sheetData);
                    if (string.IsNullOrEmpty(formula)) continue;
                    // The evaluator silently yields 0 for a ref into a sheet that
                    // does not exist; the immediate Set path skips those and caches
                    // nothing (see ExcelHandler.FormulaCache.cs sweep for the same
                    // rule), so deferring must not turn that into a wrong 0 cache.
                    if (FormulaReferencesMissingSheet(formula)) continue;
                    WriteFormulaResultToCell(cell, evaluator.TryEvaluateFull(formula));
                }
            }
        }
        catch
        {
            // Best-effort: fullCalcOnLoad is already stamped on every written
            // formula, Get evaluates on demand, and the save-time sweep refills
            // caches — so a failed flush degrades to "no cache yet", never to a
            // wrong cache.
        }
    }
}
