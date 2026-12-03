# syntax=docker/dockerfile:1
# Mirrors the linux-x64 job in .github/workflows/build.yml (publish + smoke test).
FROM mcr.microsoft.com/dotnet/sdk:10.0

ENV DOTNET_CLI_TELEMETRY_OPTOUT=1 \
    DOTNET_NOLOGO=1 \
    DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1 \
    NUGET_XMLDOC_MODE=skip \
    CMD_OP_NO_AUTO_RESIDENT=1

RUN apt-get update && apt-get install -y --no-install-recommends \
    bash ca-certificates git python3 unzip \
    && rm -rf /var/lib/apt/lists/*

COPY . /src
WORKDIR /src

# Restore online; the scan phase runs without network access.
RUN dotnet restore src/cmd_op/cmd_op.csproj -r linux-x64

RUN dotnet publish src/cmd_op/cmd_op.csproj -c Release -r linux-x64 -o /opt/cmd_op --nologo --no-restore \
    && ln -s /opt/cmd_op/cmd_op /usr/local/bin/cmd_op

# Smoke test, same as CI; a failure is reported but does not abort the build.
RUN cd /tmp \
    && (cmd_op create test_smoke.docx \
        && cmd_op add test_smoke.docx /body --type paragraph --prop text="Hello from CI" \
        && cmd_op get test_smoke.docx '/body/p[1]' \
        && cmd_op close test_smoke.docx \
        || echo "WARNING: smoke test failed") \
    && rm -f test_smoke.docx

CMD ["bash"]
