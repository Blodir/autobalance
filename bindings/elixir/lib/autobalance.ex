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

  Pass `high_os_bias: {:logarithmic, strength}` to compress very high ratings
  when balancing. Strength is a finite, non-negative number. Passing
  `high_os_bias: :logarithmic` uses strength `1.0`. The option defaults to `nil`.
  """
  @spec perform([expanded_group()], non_neg_integer(), keyword()) ::
          balance_result() | {:error, String.t()}
  defdelegate perform(groups, team_count, opts), to: Autobalance.Native
end
