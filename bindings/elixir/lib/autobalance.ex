defmodule Autobalance do
  @moduledoc "Elixir bindings for the Autobalance Rust library."

  @type expanded_group :: %{
          required(:members) => [non_neg_integer()],
          optional(:ratings) => [number()],
          optional(:names) => [String.t()],
          optional(:ranks) => [non_neg_integer()],
          optional(:group_rating) => number(),
          optional(:count) => non_neg_integer(),
          optional(:uncertainties) => [number()]
        }

  @type group :: %{
          members: [non_neg_integer()],
          ratings: [number()],
          group_rating: number(),
          count: non_neg_integer()
        }

  @type balance_result :: %{
          team_groups: %{non_neg_integer() => [group()]},
          team_players: %{non_neg_integer() => [non_neg_integer()]},
          logs: [String.t()]
        }

  @doc """
  Uses a MIP-solver to minimize the mu differentials between teams. This is effectively identical to optimizing for the trueskill game quality formula.

  `solver_timeout_sec` sets the time budget in seconds for each solver attempt (max 2). Default: `0.05`.

  `high_os_bias: {:logarithmic, strength}` deflates high rated outliers, effectively increasing their winrate. Default: `nil`.

  `low_chev_bias: true` deflates new player ratings (chev 1-3). Default: `false`.
  """
  @spec perform([expanded_group()], non_neg_integer(), keyword()) ::
          balance_result() | {:error, String.t()}
  defdelegate perform(groups, team_count, opts), to: Autobalance.Native
end
