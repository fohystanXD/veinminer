use horizon_mod_sdk::server::{Args, Player, Registration, ServerMod, entities, server_commands};

/// How far from the player's feet a villager can be picked up, in blocks.
const REACH: f64 = 4.0;
/// Marks the one spawn egg item the mod is filling, so the commands find it.
const TAG: &str = "pr_pickup_tmp";
/// The operator level the commands run at; the player's own rights do not matter.
const OP: u8 = 2;

struct Pickup;

/// The commands that turn the villager `uuid` into a spawn egg at the player's feet.
/// The egg carries the villager's whole data (trades, level, name), so using it puts
/// the same villager back. The villager is removed only when the data was copied.
fn lines(uuid: &str) -> Vec<String> {
    let egg = format!("@e[type=minecraft:item,tag={TAG},limit=1,sort=nearest]");
    let data = "Item.components.\"minecraft:entity_data\"";
    let copied = format!("execute if data entity {egg} {data}.VillagerData");
    let missing = format!("execute unless data entity {egg} {data}.VillagerData");
    vec![
        format!("tag @e[type=minecraft:item,tag={TAG}] remove {TAG}"),
        format!(
            "summon minecraft:item ~ ~ ~ {{Tags:[\"{TAG}\"],PickupDelay:10,Item:{{id:\"minecraft:villager_spawn_egg\",count:1}}}}"
        ),
        format!("data modify entity {egg} {data} set from entity {uuid}"),
        format!("data modify entity {egg} {data}.id set value \"minecraft:villager\""),
        format!("data remove entity {egg} {data}.UUID"),
        // Its stored items must not drop when it is removed: they are in the egg.
        format!("{copied} run data modify entity {uuid} Inventory set value []"),
        format!("{copied} run kill {uuid}"),
        // The copy failed: no free plain egg.
        format!("{missing} run kill {egg}"),
        format!("tag {egg} remove {TAG}"),
    ]
}

impl ServerMod for Pickup {
    fn init() -> Result<(Self, Registration), String> {
        Ok((Pickup, Registration::new().command("pickup")))
    }

    fn command(&mut self, player: &Player, _name: &str, _args: &Args) -> Result<Option<String>, String> {
        let near = entities::nearby(&player.dimension, player.x, player.y, player.z, REACH);
        let Some(villager) = near.into_iter().find(|e| e.kind == "minecraft:villager") else {
            return Ok(Some("No villager within 4 blocks.".into()));
        };
        for line in lines(&villager.uuid) {
            server_commands::run(&line, Some(player.id.as_str()), OP).map_err(|e| e.to_string())?;
        }
        Ok(Some(
            "Picked up the villager. Use the spawn egg on the ground to put it back down.".into(),
        ))
    }
}

horizon_mod_sdk::export_server_mod!(Pickup);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_the_villager_only_after_copying() {
        let l = lines("11111111-2222-3333-4444-555555555555");
        assert_eq!(l.len(), 9);
        assert!(l[2].contains("set from entity 11111111-2222-3333-4444-555555555555"));
        assert!(l[6].starts_with("execute if data entity"));
        assert!(l[6].ends_with("kill 11111111-2222-3333-4444-555555555555"));
        assert!(l[7].starts_with("execute unless data entity"));
    }
}
