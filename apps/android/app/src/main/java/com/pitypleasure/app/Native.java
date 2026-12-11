package com.pitypleasure.app;

/** The shared Rust engine (libpity_android.so). Every decision is made there. */
final class Native {
    static {
        System.loadLibrary("pity_android");
    }

    private Native() {}

    /** Open the folder holding state.txt and blocklist.txt. Returns the number of blocked names. */
    static native String open(String dir);

    /** One packet from the VPN: [0] drop, [1|ip packet] reply, [2|dns] forward, [3|dns] forward rewritten. */
    static native byte[] query(byte[] packet);

    /** The IP packet answering {@code packet}, from the resolver's reply (null: none came). */
    static native byte[] answer(byte[] packet, byte[] upstream, boolean rewritten);

    /** Same commands as the desktop "pity" tool. Reply: "ok|wait|err\n" + words. */
    static native String command(String line);

    static native boolean mayRemove();

    static native boolean acceptList(String list);
}
