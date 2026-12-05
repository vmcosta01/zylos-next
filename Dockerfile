# =============================================================================
# Zylos-Next Multi-Stage Dockerfile
# Build: cargo build --release (gateway + cockpit WASM)
# Runtime: debian:bookworm-slim (~45MB final image)
# =============================================================================

# ---------------------------------------------------------------------------
# Stage 1: Rust toolchain + build dependencies
# ---------------------------------------------------------------------------
# Mesma base Debian (bookworm) do runtime: um binário compilado numa glibc mais nova
# não roda numa mais velha.
FROM rust:1-bookworm AS builder

RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    libssl-dev \
    libsqlite3-dev \
    protobuf-compiler \
    curl \
    libclang-dev libpipewire-0.3-dev libspa-0.2-dev libxcb1-dev libxrandr-dev \
    libdbus-1-dev libgbm-dev libegl-dev libwayland-dev libdrm-dev \
    && rm -rf /var/lib/apt/lists/*

# F18.5: o cockpit sai do Trunk (o mesmo do CI e do release), com o alvo wasm32.
RUN rustup target add wasm32-unknown-unknown \
    && curl -sSfL https://github.com/trunk-rs/trunk/releases/download/v0.22.2/trunk-x86_64-unknown-linux-gnu.tar.gz \
       | tar xz -C /usr/local/bin trunk

WORKDIR /build

# Cache dependencies: copy manifests first, then source
COPY Cargo.toml Cargo.lock ./
COPY crates/ crates/
COPY apps/ apps/
# tests/zylos-e2e e examples/ são membros do workspace; sem eles o cargo não carrega o Cargo.toml.
COPY tests/ tests/
COPY examples/ examples/
# xtask (ferramentas de desenvolvimento) também é membro do workspace.
COPY xtask/ xtask/
# Modelos de playbook SOAR embutidos no gateway (include_str! em soar_api.rs).
COPY playbooks/soar/ playbooks/soar/

# Build gateway binary (release)
RUN cargo build --release --bin zylos-gateway

# Cockpit (F18.5): o gateway serve /usr/share/zylos/cockpit na própria porta. Falhar aqui
# falha a imagem: uma imagem sem interface era o defeito que o F18 corrige.
RUN cd apps/zylos-cockpit && trunk build --release --dist /build/dist/cockpit

# ---------------------------------------------------------------------------
# Stage 2: Minimal runtime image
# ---------------------------------------------------------------------------
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    libpipewire-0.3-0 libxcb1 libxcb-randr0 libxrandr2 libdbus-1-3 libgbm1 libegl1 libwayland-client0 libdrm2 \
    libsqlite3-0 \
    tini \
    curl \
    git \
    poppler-utils \
    && rm -rf /var/lib/apt/lists/* \
    && useradd -r -s /bin/false zylos

# Copy gateway binary
COPY --from=builder /build/target/release/zylos-gateway /usr/local/bin/zylos-gateway

# Cockpit (dist do Trunk, que já leva static/, ícones e fontes).
COPY --from=builder /build/dist/cockpit/ /usr/share/zylos/cockpit/

# Create data directories
RUN mkdir -p /var/lib/zylos/data /var/lib/zylos/logs /etc/zylos \
    && chown -R zylos:zylos /var/lib/zylos /etc/zylos

# Default config
COPY <<'EOF' /etc/zylos/config.toml
[server]
listen_addr = "0.0.0.0:8080"

[database]
path = "/var/lib/zylos/data/zylos.db"

[logging]
level = "info"
format = "json"
EOF

USER zylos
ENV HOME=/var/lib/zylos
# F18.1: a pasta de dados (bots, bancos, documentos, execuções) é /var/lib/zylos/data, que fica
# no volume tanto com a imagem pura quanto com o docker-compose (que monta só essa pasta).
ENV ZYLOS_DADOS=/var/lib/zylos/data
WORKDIR /var/lib/zylos
VOLUME ["/var/lib/zylos"]
# O gateway lê ZYLOS_LISTEN (padrão do binário: 127.0.0.1:3000, inacessível de fora do container)
ENV ZYLOS_LISTEN=0.0.0.0:8080
EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -f http://localhost:8080/api/v1/health || exit 1

ENTRYPOINT ["/usr/bin/tini", "--"]
CMD ["zylos-gateway"]