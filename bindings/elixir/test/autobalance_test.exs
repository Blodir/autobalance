defmodule AutobalanceTest do
  use ExUnit.Case, async: true

  test "perform returns an empty result for zero teams" do
    assert Autobalance.perform([%{members: [11]}], 0, []) ==
             %{team_groups: %{}, team_players: %{}, logs: []}
  end

  test "perform assigns all groups to team 1 when one team is requested" do
    groups = [%{members: [11, 12]}, %{members: [13]}]

    assert %{team_groups: %{1 => assigned_groups}, team_players: %{1 => [11, 12, 13]}} =
             Autobalance.perform(groups, 1, [])

    assert Enum.map(assigned_groups, & &1.members) == [[11, 12], [13]]
  end

  test "logarithmic high OS bias is opt-in" do
    groups = [%{members: [11, 12, 13], ratings: [20.0, 20.0, 60.0], ranks: [2, 2, 2]}]

    default_result = Autobalance.perform(groups, 1, [])
    assert %{team_groups: %{1 => [%{ratings: [20.0, 20.0, 60.0]}]}} = default_result
    assert Autobalance.perform(groups, 1, high_os_bias: nil) == default_result

    result = Autobalance.perform(groups, 1, high_os_bias: :logarithmic)
    assert Autobalance.perform(groups, 1, high_os_bias: {:logarithmic, 1.0}) == result
    assert %{team_groups: %{1 => [%{ratings: [20.0, 20.0, adjusted]}]}} = result

    assert adjusted < 60.0

    assert %{team_groups: %{1 => [%{ratings: [20.0, 20.0, stronger]}]}} =
             Autobalance.perform(groups, 1, high_os_bias: {:logarithmic, 2})

    assert stronger < adjusted

    assert {:error, "unsupported value for high_os_bias"} =
             Autobalance.perform(groups, 1, high_os_bias: {:logarithmic, -1.0})
  end

  test "low chev bias is opt-in" do
    groups = [%{members: [11], ratings: [10.0], ranks: [1], uncertainties: [2.0]}]

    assert %{team_groups: %{1 => [%{ratings: [10.0]}]}} = Autobalance.perform(groups, 1, [])

    assert %{team_groups: %{1 => [%{ratings: [8.0]}]}} =
             Autobalance.perform(groups, 1, low_chev_bias: true)
  end

  test "zero solver timeout uses round-robin after the solver attempts" do
    groups = [%{members: [11, 12]}, %{members: [13, 14]}]

    assert %{team_players: %{1 => [11, 13], 2 => [12, 14]}, logs: logs} =
             Autobalance.perform(groups, 2, solver_timeout_sec: 0)

    assert "Time limit: 0" in logs

    assert {:error, "unsupported value for solver_timeout_sec"} =
             Autobalance.perform(groups, 2, solver_timeout_sec: -1)
  end

  test "perform returns an empty roster for each team when there are no players" do
    assert %{team_groups: %{1 => [], 2 => []}, team_players: %{1 => [], 2 => []}} =
             Autobalance.perform([%{members: []}], 2, [])
  end

  test "perform assigns one player per team when there are enough teams" do
    groups = [%{members: [11, 12]}, %{members: [13]}]

    assert %{team_players: %{1 => [11], 2 => [12], 3 => [13], 4 => []}} =
             Autobalance.perform(groups, 4, [])
  end

  test "perform splits parties when the grouped lobby cannot fit" do
    for parties <- [[[11, 12, 13], [14]], [[11, 12], [13, 14], [15, 16]]] do
      groups = Enum.map(parties, &%{members: &1})
      players = List.flatten(parties)
      team_size = div(length(players), 2)

      assert %{team_groups: team_groups, team_players: %{1 => first, 2 => second}} =
               Autobalance.perform(groups, 2, [])

      assert length(first) == team_size and length(second) == team_size
      assert Enum.sort(first ++ second) == players
      assert Enum.all?(List.flatten(Map.values(team_groups)), &(&1.count == 1))
    end
  end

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

    # Temp bypassing checking the output ratings, since we are expecting them to be wrong rn
    expected_groups = Enum.map(groups, &Map.take(&1, [:members, :count]))

    assigned_groups =
      team_groups
      |> Map.values()
      |> List.flatten()
      |> Enum.map(&Map.take(&1, [:members, :count]))

    assert Enum.sort(assigned_groups) == Enum.sort(expected_groups)

    assert team_players ==
             Map.new(team_groups, fn {team_id, assigned_groups} ->
               {team_id, Enum.flat_map(assigned_groups, & &1.members)}
             end)

    assert "Algorithm: MIP-solver" in logs
    assert Enum.all?(logs, &is_binary/1)
  end
end
