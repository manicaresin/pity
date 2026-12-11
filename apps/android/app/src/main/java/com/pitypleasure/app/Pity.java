package com.pitypleasure.app;

import android.content.Context;
import android.content.pm.PackageInfo;
import android.content.pm.PackageManager;

import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;

/** Opens the engine once per process, with the list shipped inside the app. */
final class Pity {
    private static boolean opened;

    private Pity() {}

    static synchronized void open(Context c) {
        if (opened) return;
        File dir = c.getFilesDir();
        File list = new File(dir, "blocklist.txt");
        File stamp = new File(dir, "list-from-version");
        String version = String.valueOf(installedAt(c));
        // First run, or an updated app with a newer list inside: copy it out.
        if (!list.exists() || !version.equals(read(stamp))) {
            try (InputStream in = c.getAssets().open("blocklist.txt");
                 OutputStream out = new FileOutputStream(list)) {
                byte[] buf = new byte[64 * 1024];
                for (int n; (n = in.read(buf)) > 0; ) out.write(buf, 0, n);
                write(stamp, version);
            } catch (Exception ignored) {
                // The engine still blocks DoH, SafeSearch bypasses and your own sites.
            }
        }
        Native.open(dir.getAbsolutePath());
        opened = true;
    }

    /** Splits "ok|wait|err\nwords" into its two parts. */
    static String[] reply(String r) {
        int i = r.indexOf('\n');
        return i < 0 ? new String[] {r, ""} : new String[] {r.substring(0, i), r.substring(i + 1).trim()};
    }

    /** Changes with every install or update of the app. */
    private static long installedAt(Context c) {
        try {
            PackageInfo p = c.getPackageManager().getPackageInfo(c.getPackageName(), 0);
            return p.lastUpdateTime;
        } catch (PackageManager.NameNotFoundException e) {
            return 0;
        }
    }

    private static String read(File f) {
        try (InputStream in = new java.io.FileInputStream(f)) {
            java.io.ByteArrayOutputStream b = new java.io.ByteArrayOutputStream();
            byte[] buf = new byte[256];
            for (int n; (n = in.read(buf)) > 0; ) b.write(buf, 0, n);
            return b.toString("UTF-8").trim();
        } catch (Exception e) {
            return "";
        }
    }

    private static void write(File f, String s) throws Exception {
        try (OutputStream out = new FileOutputStream(f)) {
            out.write(s.getBytes("UTF-8"));
        }
    }
}
