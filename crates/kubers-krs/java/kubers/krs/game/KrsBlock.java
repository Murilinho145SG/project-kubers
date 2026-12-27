package kubers.krs.game;

import net.minecraft.core.BlockPos;
import net.minecraft.core.registries.Registries;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.InteractionResult;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.SoundType;
import net.minecraft.world.level.block.state.BlockBehaviour;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.phys.BlockHitResult;

/** A block of a mod. */
final class KrsBlock extends Block {
    private final KrsMod mod;

    KrsBlock(KrsMod mod, Identifier id, Content.BlockAbout about) {
        super(BlockBehaviour.Properties.of()
                .setId(ResourceKey.create(Registries.BLOCK, id))
                .strength(about.hardness())
                .sound(sound(about.sound()))
                .lightLevel(state -> about.light()));
        this.mod = mod;
    }

    private static SoundType sound(String name) {
        return switch (name) {
            case "glass" -> SoundType.GLASS;
            case "grass" -> SoundType.GRASS;
            case "gravel" -> SoundType.GRAVEL;
            case "metal" -> SoundType.METAL;
            case "sand" -> SoundType.SAND;
            case "wood" -> SoundType.WOOD;
            case "wool" -> SoundType.WOOL;
            default -> SoundType.STONE;
        };
    }

    @Override
    protected InteractionResult useWithoutItem(
            BlockState state, Level level, BlockPos pos, Player player, BlockHitResult hit) {
        // Only the server's side has the program run, and what it decides counts.
        return level.isClientSide() || mod.useBlock(level, pos, player)
                ? InteractionResult.SUCCESS
                : InteractionResult.PASS;
    }
}
