package com.hlysine.create_connected.content.dashboard;

import net.createmod.catnip.annotations.ClientOnly;
import net.minecraft.network.chat.Component;
import net.minecraft.world.entity.player.Player;

@ClientOnly
public class DashboardClientLogic {
    static void tryDisplay(DashboardBlockEntity dashboard) {
        boolean success = dashboard.displayStatus();
        if (!success && dashboard.wasDisplaying) {
            Player player = ClientPlayerAccess.getPlayer();
            if (player != null) {
                if (!dashboard.getBlockState().getValue(DashboardBlock.OPEN))
                    DashboardBlockEntity.displayOpenStatus(player, false); // avoid flickering on wrench by displaying the open status instead of empty
                else
                    player.displayClientMessage(Component.empty(), true);
            }
        }
        dashboard.wasDisplaying = success;
    }
}
