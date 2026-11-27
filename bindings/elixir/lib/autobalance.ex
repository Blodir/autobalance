defmodule Autobalance do
  @moduledoc "Elixir bindings for the Autobalance Rust library."

  @type expanded_group :: %{
          members: [non_neg_integer()],
          ratings: [number()],
          names: [String.t()],
          ranks: [non_neg_integer()],
          group_rating: number(),
          count: non_neg_integer(),
          uncertainties: [number()]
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
  Assigns whole groups to teams in input order, cycling through teams starting at 1.

  A team count of zero returns `{:error, :invalid_team_count}`.
  """
  @spec perform([expanded_group()], non_neg_integer(), keyword()) ::
          balance_result() | {:error, :invalid_team_count}
  defdelegate perform(groups, team_count, opts), to: Autobalance.Native
end
