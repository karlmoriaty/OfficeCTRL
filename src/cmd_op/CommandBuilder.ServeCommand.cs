// Copyright 2026 karlmoriaty (https://github.com/karlmoriaty)
// SPDX-License-Identifier: Apache-2.0

using System.CommandLine;
using System.Net;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using System.Text.Json.Nodes;
using CmdOp.Core;

namespace CmdOp;

static partial class CommandBuilder
{
    private const long ServeMaxBodyBytes = 1024 * 1024;
    private static readonly SemaphoreSlim ServeExecGate = new(1, 1);

    private static Command BuildServeCommand(Option<bool> jsonOption)
    {
        var hostOpt = new Option<string>("--host") { Description = "Bind address (default 127.0.0.1). Non-loopback hosts require --token.", DefaultValueFactory = _ => "127.0.0.1" };
        var portOpt = new Option<int>("--port") { Description = "Bind port (default 26316)", DefaultValueFactory = _ => 26316 };
        var tokenOpt = new Option<string?>("--token") { Description = "Bearer token required on every request. Also read from CMD_OP_SERVE_TOKEN. Required for non-loopback binds." };

        var serveCommand = new Command("serve",
            "Run a local HTTP API for automation/SDKs. GET /healthz returns status; POST /v1/exec with {\"args\":[\"view\",\"file\",\"stats\"]} runs one CLI command and returns {exit,stdout,stderr}. Binds loopback by default.");
        serveCommand.Add(hostOpt);
        serveCommand.Add(portOpt);
        serveCommand.Add(tokenOpt);
        serveCommand.Add(jsonOption);

        serveCommand.SetAction(result => { var json = result.GetValue(jsonOption); return SafeRun(() =>
        {
            var host = result.GetValue(hostOpt) ?? "127.0.0.1";
            var port = result.GetValue(portOpt);
            var token = result.GetValue(tokenOpt) ?? Environment.GetEnvironmentVariable("CMD_OP_SERVE_TOKEN");
            if (port is < 1 or > 65535)
                throw new CliException($"Invalid --port {port}: must be 1-65535.") { Code = "invalid_value" };

            var loopback = host is "127.0.0.1" or "localhost" or "::1";
            if (!loopback && string.IsNullOrEmpty(token))
                throw new CliException("Refusing to bind a non-loopback address without a token: commands can create, edit, and delete files here.")
                {
                    Code = "token_required",
                    Suggestion = "Pass --token <secret> (or set CMD_OP_SERVE_TOKEN), or keep the default 127.0.0.1 bind.",
                };

            return RunHttpServe(host, port, token, json);
        }, json); });

        return serveCommand;
    }

    private static int RunHttpServe(string host, int port, string? token, bool json)
    {
        var prefixHost = host == "::1" ? "[::1]" : host;
        var prefix = $"http://{prefixHost}:{port}/";
        var listener = new HttpListener();
        listener.Prefixes.Add(prefix);
        try
        {
            listener.Start();
        }
        catch (HttpListenerException ex)
        {
            throw new CliException($"Cannot bind {prefix}: {ex.Message}")
            {
                Code = "serve_bind_failed",
                Suggestion = "Pick another --port, or on Windows reserve the URL once: netsh http add urlacl url=" + prefix + " user=%USERNAME%",
            };
        }

        using var cts = new CancellationTokenSource();
        Console.CancelKeyPress += (_, e) => { e.Cancel = true; cts.Cancel(); };
        AppDomain.CurrentDomain.ProcessExit += (_, _) => cts.Cancel();

        var loopback = host is "127.0.0.1" or "localhost" or "::1";
        var serveMsg = $"cmd_op HTTP API listening on {prefix} (loopback: {loopback}; auth: {(string.IsNullOrEmpty(token) ? "off" : "bearer")}). Ctrl+C to stop.";
        if (json) Console.WriteLine(OutputFormatter.WrapEnvelopeText(serveMsg));
        else Console.WriteLine(serveMsg);

        var acceptTask = AcceptLoopAsync(listener, token, cts.Token);
        cts.Token.WaitHandle.WaitOne();
        try { listener.Stop(); } catch { }
        try { acceptTask.GetAwaiter().GetResult(); } catch { }
        return 0;
    }

    private static async Task AcceptLoopAsync(HttpListener listener, string? token, CancellationToken ct)
    {
        while (!ct.IsCancellationRequested)
        {
            HttpListenerContext ctx;
            try { ctx = await listener.GetContextAsync().ConfigureAwait(false); }
            catch (HttpListenerException) { break; }
            catch (ObjectDisposedException) { break; }

            _ = Task.Run(() => HandleHttpRequestAsync(ctx, token));
        }
    }

    private static async Task HandleHttpRequestAsync(HttpListenerContext ctx, string? token)
    {
        var req = ctx.Request;
        var res = ctx.Response;
        try
        {
            if (!string.IsNullOrEmpty(token) && !HasValidToken(req, token))
            {
                await WriteJsonAsync(res, 401, new JsonObject
                {
                    ["error"] = "unauthorized",
                    ["message"] = "Missing or invalid bearer token.",
                }).ConfigureAwait(false);
                return;
            }

            var path = req.Url?.AbsolutePath.TrimEnd('/') ?? "";
            if (req.HttpMethod == "GET" && (path == "/healthz" || path == "/v1/health"))
            {
                var version = typeof(CommandBuilder).Assembly.GetName().Version?.ToString(3) ?? "0.0.0";
                await WriteJsonAsync(res, 200, new JsonObject
                {
                    ["ok"] = true,
                    ["name"] = "cmd_op",
                    ["version"] = version,
                }).ConfigureAwait(false);
                return;
            }

            if (path != "/v1/exec")
            {
                await WriteJsonAsync(res, 404, new JsonObject { ["error"] = "not_found" }).ConfigureAwait(false);
                return;
            }
            if (req.HttpMethod != "POST")
            {
                res.AddHeader("Allow", "POST");
                await WriteJsonAsync(res, 405, new JsonObject { ["error"] = "method_not_allowed" }).ConfigureAwait(false);
                return;
            }
            if (req.ContentLength64 > ServeMaxBodyBytes)
            {
                await WriteJsonAsync(res, 413, new JsonObject { ["error"] = "payload_too_large", ["limit"] = ServeMaxBodyBytes }).ConfigureAwait(false);
                return;
            }

            string body;
            using (var reader = new StreamReader(req.InputStream, Encoding.UTF8))
                body = await reader.ReadToEndAsync().ConfigureAwait(false);

            string[] argv;
            try
            {
                var root = JsonNode.Parse(body) as JsonObject;
                if (root?["args"] is not JsonArray argsArray)
                {
                    await WriteJsonAsync(res, 400, new JsonObject
                    {
                        ["error"] = "invalid_request",
                        ["message"] = "Body must be {\"args\":[\"view\",\"file.docx\",\"stats\"]}.",
                    }).ConfigureAwait(false);
                    return;
                }
                argv = argsArray.Select(a => a?.GetValue<string>() ?? "").ToArray();
            }
            catch (JsonException ex)
            {
                await WriteJsonAsync(res, 400, new JsonObject { ["error"] = "invalid_json", ["message"] = ex.Message }).ConfigureAwait(false);
                return;
            }

            if (argv.Length == 0)
            {
                await WriteJsonAsync(res, 400, new JsonObject { ["error"] = "invalid_request", ["message"] = "args must not be empty." }).ConfigureAwait(false);
                return;
            }
            if (argv[0] is "serve" or "watch" or "mcp" or "mcp-serve" or "__resident-serve__" or "install")
            {
                await WriteJsonAsync(res, 400, new JsonObject
                {
                    ["error"] = "command_not_allowed",
                    ["message"] = $"'{argv[0]}' is a long-running or installer command and cannot run through /v1/exec.",
                }).ConfigureAwait(false);
                return;
            }

            // Console redirection inside RunCliRaw is process-global, so CLI
            // executions must not overlap.
            await ServeExecGate.WaitAsync().ConfigureAwait(false);
            McpServer.CliResult cli;
            try { cli = McpServer.RunCliRaw(argv); }
            finally { ServeExecGate.Release(); }

            await WriteJsonAsync(res, 200, new JsonObject
            {
                ["exit"] = cli.Exit,
                ["stdout"] = cli.Stdout,
                ["stderr"] = cli.Stderr,
            }).ConfigureAwait(false);
        }
        catch (Exception ex)
        {
            try
            {
                await WriteJsonAsync(res, 500, new JsonObject { ["error"] = "internal_error", ["message"] = ex.Message }).ConfigureAwait(false);
            }
            catch { /* client disconnected */ }
        }
    }

    private static bool HasValidToken(HttpListenerRequest req, string token)
    {
        var header = req.Headers["Authorization"];
        var supplied = header != null && header.StartsWith("Bearer ", StringComparison.OrdinalIgnoreCase)
            ? header["Bearer ".Length..].Trim()
            : req.Headers["X-Cmd-Op-Token"];
        if (string.IsNullOrEmpty(supplied)) return false;
        var a = Encoding.UTF8.GetBytes(supplied);
        var b = Encoding.UTF8.GetBytes(token);
        return a.Length == b.Length && CryptographicOperations.FixedTimeEquals(a, b);
    }

    private static async Task WriteJsonAsync(HttpListenerResponse res, int status, JsonObject body)
    {
        var bytes = Encoding.UTF8.GetBytes(body.ToJsonString(OutputFormatter.PublicJsonOptions));
        res.StatusCode = status;
        res.ContentType = "application/json; charset=utf-8";
        res.ContentLength64 = bytes.Length;
        await res.OutputStream.WriteAsync(bytes).ConfigureAwait(false);
        res.Close();
    }
}
