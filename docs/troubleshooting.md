# Troubleshooting

## Exit codes

- `0` - the command landed.
- `1` - failed; the JSON envelope carries `error` (when `--json` is used).
- `2` - ran with caveats; check `warnings[]` and `success` - it can be `false`
  when every requested property was refused.

## Check what a document actually contains

- `officectrl validate file.docx` - OpenXML schema validation.
- `officectrl view file.docx issues` - structural and content problems
  (overflow, placeholders, unevaluated formulas/fields, broken references).
- `officectrl view file.docx text` - plain text, useful to grep for leftover
  `xxxx`, `lorem`, `<TODO>` or `{{...}}` placeholders.
- `officectrl view file.xlsx html --out out.html` - inspect exactly what an agent
  would see.

## The file on disk looks stale

Edits made through a resident live in memory until flushed. Use `save` to write
to disk and keep the resident warm, or `close` to write and stop it. A resident
also auto-flushes shortly after going idle (adaptive 2-10 s). For pipelines where
another program reads after every command, set `OFFICECTRL_RESIDENT_FLUSH=each`.

If a resident still pins a path, `create` refuses with `file_locked`. Close it
first; `create --force` overwrites the file but does not release a resident lock.

## Batch failed halfway

`batch` is atomic by default: any failed item rolls back the whole batch. Use
`--best-effort` to keep partial progress or `--stop-on-error` to abort early.

## Shell eats square brackets

Most shells expand `[brackets]` in paths. Quote selectors:
`officectrl get doc.docx "/body/p[1]"`.

## Watch preview does not refresh

The preview refreshes when officectrl modifies the document; edits made by other
programs are not detected. The default port is 26315 - pass `--port <n>` if it is
already taken, and `officectrl unwatch file.pptx` to stop a stray server.

## Installer cannot find a release

`install.sh` / `install.ps1` / the npm postinstall download binaries from GitHub
Releases. If no release assets exist yet for this repository, build from source
instead:

```bash
dotnet publish src/officectrl/officectrl.csproj -c Release -r win-x64 -o publish
```

Adjust `-r` for other platforms. See the [README](../README.md) for the current
install instructions.

## Python SDK on non-standard Windows Python

The SDK derives the resident's named-pipe name from the canonical file path. Use
the official Windows CPython build; MSYS2/mingw Python can report paths with
forward slashes, which changes the hash and makes the pipe lookup fail.