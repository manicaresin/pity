package com.pitypleasure.app;

import android.app.admin.DeviceAdminReceiver;
import android.content.Context;
import android.content.Intent;

/** Android asks this before switching off removal protection: we answer with the words of the day. */
public class AdminReceiver extends DeviceAdminReceiver {
    @Override
    public CharSequence onDisableRequested(Context c, Intent intent) {
        Pity.open(c);
        String[] r = Pity.reply(Native.command("uninstall-attempt"));
        if (r[0].equals("ok")) return r[1];
        return r[1] + "\n\nYou can still go ahead, but you promised yourself these 7 days. Tap Cancel to stay.";
    }
}
