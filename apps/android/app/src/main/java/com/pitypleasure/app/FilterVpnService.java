package com.pitypleasure.app;

import android.app.PendingIntent;
import android.content.Intent;
import android.net.VpnService;
import android.os.ParcelFileDescriptor;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.net.DatagramPacket;
import java.net.DatagramSocket;
import java.net.HttpURLConnection;
import java.net.InetSocketAddress;
import java.net.URL;
import java.util.Arrays;
import java.util.concurrent.ArrayBlockingQueue;
import java.util.concurrent.Executors;
import java.util.concurrent.ScheduledExecutorService;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;

/**
 * A VPN that carries only name lookups. Android sends every app's lookups to
 * a private address inside this VPN; the engine answers blocked names itself
 * and passes the rest to Cloudflare for Families. All other traffic never
 * enters the VPN, so speed and battery are unaffected.
 */
public class FilterVpnService extends VpnService {
    static final String OWN_ADDRESS = "10.111.222.1";
    static final String DNS_ADDRESS = "10.111.222.2";
    static final InetSocketAddress[] UPSTREAM = {
        new InetSocketAddress("1.1.1.3", 53), new InetSocketAddress("1.0.0.3", 53),
    };
    static final String LIST_URL =
        "https://raw.githubusercontent.com/StevenBlack/hosts/master/alternates/porn-only/hosts";
    static final long DAY_MS = 24L * 60 * 60 * 1000;

    static volatile boolean running;

    private ParcelFileDescriptor tun;
    private FileOutputStream out;
    private ThreadPoolExecutor pool;
    private ScheduledExecutorService timer;

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        Pity.open(this);
        if (tun == null) start();
        return START_STICKY;
    }

    private void start() {
        Intent open = new Intent(this, MainActivity.class);
        Builder b = new Builder()
            .setSession("Pitypleasure")
            .addAddress(OWN_ADDRESS, 32)
            .addDnsServer(DNS_ADDRESS)
            .addRoute(DNS_ADDRESS, 32)
            .setMtu(1500)
            .setBlocking(true)
            .setConfigureIntent(PendingIntent.getActivity(this, 0, open, PendingIntent.FLAG_IMMUTABLE));
        tun = b.establish();
        if (tun == null) { // permission not given yet
            stopSelf();
            return;
        }
        out = new FileOutputStream(tun.getFileDescriptor());
        // Bounded: a flood of lookups is dropped, never piled up in memory.
        pool = new ThreadPoolExecutor(4, 16, 30, TimeUnit.SECONDS,
            new ArrayBlockingQueue<>(256), new ThreadPoolExecutor.DiscardPolicy());
        running = true;
        Thread reader = new Thread(this::readLoop, "pity-dns");
        reader.start();
        timer = Executors.newSingleThreadScheduledExecutor();
        timer.scheduleWithFixedDelay(this::heartbeat, 0, 60, TimeUnit.SECONDS);
    }

    private void readLoop() {
        byte[] buf = new byte[32767];
        try (FileInputStream in = new FileInputStream(tun.getFileDescriptor())) {
            while (running) {
                int n = in.read(buf);
                if (n <= 0) continue;
                final byte[] packet = Arrays.copyOf(buf, n);
                final byte[] r = Native.query(packet);
                if (r == null || r.length == 0 || r[0] == 0) continue;
                final byte[] body = Arrays.copyOfRange(r, 1, r.length);
                if (r[0] == 1) {
                    send(body);
                } else {
                    final boolean rewritten = r[0] == 3;
                    pool.execute(() -> send(Native.answer(packet, ask(body), rewritten)));
                }
            }
        } catch (Exception e) {
            // The VPN was closed.
        }
    }

    private byte[] ask(byte[] query) {
        for (InetSocketAddress up : UPSTREAM) {
            try (DatagramSocket s = new DatagramSocket()) {
                protect(s);
                s.setSoTimeout(1500);
                s.send(new DatagramPacket(query, query.length, up));
                byte[] buf = new byte[4096];
                DatagramPacket p = new DatagramPacket(buf, buf.length);
                s.receive(p);
                return Arrays.copyOf(buf, p.getLength());
            } catch (Exception e) {
                // try the next resolver
            }
        }
        return null;
    }

    private void send(byte[] packet) {
        if (packet == null) return;
        synchronized (this) {
            try {
                out.write(packet);
            } catch (Exception ignored) {
            }
        }
    }

    /** Every minute: advance the 7-day clocks, keep device-owner rules right, refresh the list daily. */
    private void heartbeat() {
        Native.command("tick");
        Guard.apply(this);
        File list = new File(getFilesDir(), "blocklist.txt");
        if (System.currentTimeMillis() - list.lastModified() > DAY_MS) {
            refreshList(list);
        }
    }

    private void refreshList(File list) {
        String text = null;
        try {
            HttpURLConnection c = (HttpURLConnection) new URL(LIST_URL).openConnection();
            c.setConnectTimeout(30000);
            c.setReadTimeout(60000);
            try (InputStream in = c.getInputStream()) {
                ByteArrayOutputStream b = new ByteArrayOutputStream();
                byte[] buf = new byte[64 * 1024];
                for (int n; (n = in.read(buf)) > 0 && b.size() < 30_000_000; ) b.write(buf, 0, n);
                text = b.toString("UTF-8");
            } finally {
                c.disconnect();
            }
        } catch (Exception ignored) {
        }
        if (text == null || !Native.acceptList(text)) {
            // Keep the old list; try again tomorrow, not every minute.
            list.setLastModified(System.currentTimeMillis());
        }
    }

    private void shutdown() {
        running = false;
        if (timer != null) timer.shutdownNow();
        if (pool != null) pool.shutdownNow();
        try {
            if (tun != null) tun.close();
        } catch (Exception ignored) {
        }
        tun = null;
    }

    @Override
    public void onRevoke() {
        shutdown();
        super.onRevoke();
    }

    @Override
    public void onDestroy() {
        shutdown();
        super.onDestroy();
    }
}
