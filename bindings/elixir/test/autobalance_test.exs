defmodule AutobalanceTest do
  use ExUnit.Case, async: true

  test "perform returns consistent team assignments for expanded groups" do
    groups = [
      %{
        members: [11, 12],
        ratings: [10.0, 20.0],
        names: ["Alice", "Bob"],
        ranks: [1, 2],
        group_rating: 30.0,
        count: 2,
        uncertainties: [2.0, 3.0]
      },
      %{
        members: [13],
        ratings: [15.0],
        names: ["Carol"],
        ranks: [1],
        group_rating: 15.0,
        count: 1,
        uncertainties: [2.5]
      }
    ]

    assert %{team_groups: team_groups, team_players: team_players, logs: logs} =
             Autobalance.perform(groups, 2, [])

    assert Enum.sort(Map.keys(team_groups)) == [1, 2]

    expected_groups = Enum.map(groups, &Map.take(&1, [:members, :ratings, :group_rating, :count]))
    assert Enum.sort(List.flatten(Map.values(team_groups))) == Enum.sort(expected_groups)

    assert team_players ==
             Map.new(team_groups, fn {team_id, assigned_groups} ->
               {team_id, Enum.flat_map(assigned_groups, & &1.members)}
             end)

    assert is_list(logs) and Enum.all?(logs, &is_binary/1)
  end
end
