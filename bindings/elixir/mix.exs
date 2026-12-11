defmodule Autobalance.MixProject do
  use Mix.Project

  @version "0.1.3"

  def project do
    source_url = source_url()
    build_from_source = build_from_source?(source_url)

    [
      app: :autobalance,
      version: @version,
      elixir: ">= 1.19.4",
      description: "Elixir bindings for the Autobalance Rust library",
      autobalance_source_url: source_url,
      autobalance_build_from_source: build_from_source,
      deps: deps(build_from_source),
      package: package(source_url)
    ]
  end

  defp deps(build_from_source) do
    precompiled = [{:rustler_precompiled, "~> 0.10.1"}]

    if build_from_source do
      [{:rustler, "~> 0.38.0", runtime: false} | precompiled]
    else
      precompiled
    end
  end

  defp package(source_url) do
    [
      licenses: ["MIT"],
      links: if(source_url, do: %{"GitHub" => source_url}, else: %{}),
      files: ~w(
        lib mix.exs README.md LICENSE
        release-source.txt checksum-Elixir.Autobalance.Native.exs
      )
    ]
  end

  defp build_from_source?(source_url) do
    File.regular?(Path.join(__DIR__, "native/autobalance_nif/Cargo.toml")) and
      (is_nil(source_url) or System.get_env("AUTOBALANCE_BUILD") in ["1", "true"])
  end

  defp source_url do
    case File.read(Path.join(__DIR__, "release-source.txt")) do
      {:ok, url} ->
        String.trim(url)

      {:error, :enoent} ->
        nil

      {:error, reason} ->
        raise File.Error, reason: reason, action: "read", path: "release-source.txt"
    end
  end
end
