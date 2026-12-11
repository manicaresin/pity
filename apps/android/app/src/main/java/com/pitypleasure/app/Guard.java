package com.pitypleasure.app;

import android.app.admin.DevicePolicyManager;
import android.content.ComponentName;
import android.content.Context;
import android.os.Build;
import android.os.UserManager;

/**
 * Removal protection. As a normal device admin, Android asks before removal
 * and shows the words of the day. As device owner (set once with adb, see the
 * README), the app truly cannot be removed or switched off until the 7 days
 * pass; then every restriction is lifted by itself.
 */
final class Guard {
    private Guard() {}

    static ComponentName admin(Context c) {
        return new ComponentName(c, AdminReceiver.class);
    }

    static boolean isAdmin(Context c) {
        return c.getSystemService(DevicePolicyManager.class).isAdminActive(admin(c));
    }

    static boolean isOwner(Context c) {
        return c.getSystemService(DevicePolicyManager.class).isDeviceOwnerApp(c.getPackageName());
    }

    static void apply(Context c) {
        if (!isOwner(c)) return;
        DevicePolicyManager dpm = c.getSystemService(DevicePolicyManager.class);
        ComponentName a = admin(c);
        String pkg = c.getPackageName();
        boolean free = Native.mayRemove();
        try {
            dpm.setUninstallBlocked(a, pkg, !free);
            dpm.setAlwaysOnVpnPackage(a, free ? null : pkg, false);
        } catch (Exception ignored) {
        }
        String[] rules = Build.VERSION.SDK_INT >= 29
            ? new String[] {UserManager.DISALLOW_CONFIG_VPN, UserManager.DISALLOW_SAFE_BOOT, UserManager.DISALLOW_CONFIG_PRIVATE_DNS}
            : new String[] {UserManager.DISALLOW_CONFIG_VPN, UserManager.DISALLOW_SAFE_BOOT};
        for (String r : rules) {
            if (free) dpm.clearUserRestriction(a, r);
            else dpm.addUserRestriction(a, r);
        }
        if (!free && Build.VERSION.SDK_INT >= 29) {
            try {
                dpm.setGlobalPrivateDnsModeOpportunistic(a);
            } catch (Exception ignored) {
            }
        }
    }

    /** After the 7 days: lift every restriction and step down, so normal removal works. */
    static void release(Context c) {
        if (!Native.mayRemove()) return;
        DevicePolicyManager dpm = c.getSystemService(DevicePolicyManager.class);
        apply(c);
        if (isOwner(c)) dpm.clearDeviceOwnerApp(c.getPackageName());
        else if (isAdmin(c)) dpm.removeActiveAdmin(admin(c));
    }
}
