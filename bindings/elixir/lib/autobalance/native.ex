defmodule Autobalance.Native do
  @moduledoc false
  @external_resource Path.expand("../../release-source.txt", __DIR__)

  version = Mix.Project.config()[:version]
  source_url = Mix.Project.config()[:autobalance_source_url]

  use RustlerPrecompiled,
    otp_app: :autobalance,
    crate: "autobalance_nif",
    version: version,
    base_url: "#{source_url || "https://github.com"}/releases/download/v#{version}",
    force_build: Mix.Project.config()[:autobalance_build_from_source],
    nif_versions: ["2.15"],
    targets: ~w(
      aarch64-apple-darwin
      aarch64-unknown-linux-gnu
      x86_64-apple-darwin
      x86_64-pc-windows-msvc
      x86_64-unknown-linux-gnu
    )

  def perform(_groups, _team_count, _opts), do: :erlang.nif_error(:nif_not_loaded)
end
