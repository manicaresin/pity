package com.pitypleasure.app;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.admin.DevicePolicyManager;
import android.content.Intent;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.net.ConnectivityManager;
import android.net.LinkProperties;
import android.net.Uri;
import android.net.VpnService;
import android.os.Build;
import android.os.Bundle;
import android.provider.Settings;
import android.text.InputType;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

/** One calm screen: status, protection switches, your own sites, and the 7-day promise. */
public class MainActivity extends Activity {
    // The same colours as pitypleasure.com.
    static final int SKY = Color.parseColor("#1e4c72");
    static final int PAPER = Color.parseColor("#f4ead6");
    static final int CREAM = Color.parseColor("#f8efdc");
    static final int PINE = Color.parseColor("#363b32");
    static final int SAFFRON = Color.parseColor("#d9a02a");
    static final int RED = Color.parseColor("#b5401d");
    static final int ASK_VPN = 1;

    private LinearLayout root;
    private TextView status;
    private TextView sites;
    private Button vpnButton;
    private Button adminButton;
    private TextView warning;

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        Pity.open(this);
        getWindow().setStatusBarColor(SKY);

        ScrollView scroll = new ScrollView(this);
        scroll.setBackgroundColor(PAPER);
        scroll.setFitsSystemWindows(true);
        root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        int pad = dp(20);
        root.setPadding(pad, pad, pad, pad * 2);
        scroll.addView(root);
        setContentView(scroll);

        TextView title = text("Pitypleasure", 30, SKY);
        title.setTypeface(Typeface.SERIF, Typeface.BOLD);
        root.addView(title);
        root.addView(text("Choose your freedom once.", 17, PINE));
        gap(12);

        status = text("", 15, PINE);
        status.setBackground(card(CREAM));
        status.setPadding(dp(16), dp(14), dp(16), dp(14));
        root.addView(status);
        warning = text("", 14, RED);
        root.addView(warning);
        gap(8);

        vpnButton = button("Turn on protection", SKY, v -> askVpn());
        root.addView(vpnButton);
        adminButton = button("Protect against quick removal", SKY, v -> askAdmin());
        root.addView(adminButton);
        root.addView(button("Keep it on after restarts", SAFFRON, v -> openVpnSettings()));
        root.addView(text("In the screen that opens, tap the gear next to Pitypleasure and turn on “Always-on VPN”.", 13, PINE));

        gap(20);
        root.addView(heading("Block more sites"));
        root.addView(text("One or many, separated by spaces, commas or new lines. Blocked at once, in every app.", 13, PINE));
        EditText addBox = input("site.com, another-site.com");
        root.addView(addBox);
        root.addView(button("Block for everyone", SKY, v -> {
            say(Pity.reply(Native.command("add " + addBox.getText()))[1]);
            addBox.setText("");
            refresh();
        }));
        sites = text("", 14, PINE);
        root.addView(sites);
        EditText unblockBox = input("a site from your list");
        root.addView(unblockBox);
        root.addView(button("Unblock after 7 days", PINE, v -> {
            say(Pity.reply(Native.command("unblock " + unblockBox.getText()))[1]);
            refresh();
        }));

        gap(28);
        root.addView(button("I want to remove Pitypleasure", RED, v -> askRemove()));
    }

    /** Launch extra "start": turn protection on (used by the automated device test; it can only switch on). */
    @Override
    protected void onPostCreate(Bundle saved) {
        super.onPostCreate(saved);
        if (getIntent().getBooleanExtra("start", false)) askVpn();
    }

    @Override
    protected void onResume() {
        super.onResume();
        refresh();
    }

    private void refresh() {
        boolean on = FilterVpnService.running;
        String s = Pity.reply(Native.command("status"))[1];
        String head = on ? "✔ Protection is on." : "✖ Protection is off. Tap “Turn on protection”.";
        status.setText(String.join("\n", head, s));
        vpnButton.setVisibility(on ? View.GONE : View.VISIBLE);
        adminButton.setVisibility(Guard.isAdmin(this) ? View.GONE : View.VISIBLE);
        String list = Pity.reply(Native.command("list"))[1];
        sites.setText(list.isEmpty() ? "Your own list is empty." : "Your own list:\n" + list.replace('\t', ' '));
        warning.setText(privateDnsWarning());
    }

    /** Android's "Private DNS" with a named provider skips any filter. */
    private String privateDnsWarning() {
        if (Build.VERSION.SDK_INT < 28 || Guard.isOwner(this)) return "";
        ConnectivityManager cm = getSystemService(ConnectivityManager.class);
        LinkProperties lp = cm.getLinkProperties(cm.getActiveNetwork());
        if (lp == null || lp.getPrivateDnsServerName() == null) return "";
        return "Private DNS is set to " + lp.getPrivateDnsServerName()
            + ", which goes around Pitypleasure. Settings › Network › Private DNS › Automatic.";
    }

    private void askVpn() {
        Intent consent = VpnService.prepare(this);
        if (consent != null) startActivityForResult(consent, ASK_VPN);
        else startVpn();
    }

    @Override
    protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        if (request == ASK_VPN && result == RESULT_OK) startVpn();
    }

    private void startVpn() {
        startService(new Intent(this, FilterVpnService.class));
        status.postDelayed(this::refresh, 600);
    }

    private void askAdmin() {
        Intent i = new Intent(DevicePolicyManager.ACTION_ADD_DEVICE_ADMIN);
        i.putExtra(DevicePolicyManager.EXTRA_DEVICE_ADMIN, Guard.admin(this));
        i.putExtra(DevicePolicyManager.EXTRA_ADD_EXPLANATION,
            "With this on, removing Pitypleasure takes an extra step, and you'll see a kind word first.");
        startActivity(i);
    }

    private void openVpnSettings() {
        startActivity(new Intent(Settings.ACTION_VPN_SETTINGS));
    }

    private void askRemove() {
        String[] r = Pity.reply(Native.command("remove"));
        AlertDialog.Builder d = new AlertDialog.Builder(this).setMessage(r[1]);
        if (r[0].equals("ok")) {
            d.setTitle("The choice is yours")
                .setPositiveButton("Remove now", (x, y) -> {
                    Guard.release(this);
                    startActivity(new Intent(Intent.ACTION_DELETE, Uri.parse("package:" + getPackageName())));
                })
                .setNegativeButton("Stay protected", (x, y) -> stay());
        } else {
            d.setTitle("Not yet. Breathe.")
                .setPositiveButton("Stay protected", (x, y) -> stay())
                .setNegativeButton("Keep waiting", null);
        }
        d.show();
        refresh();
    }

    private void stay() {
        say(Pity.reply(Native.command("stay"))[1]);
        refresh();
    }

    private void say(String words) {
        new AlertDialog.Builder(this).setMessage(words).setPositiveButton("OK", null).show();
    }

    // Small view helpers.

    private int dp(int v) {
        return Math.round(v * getResources().getDisplayMetrics().density);
    }

    private void gap(int h) {
        View v = new View(this);
        root.addView(v, new LinearLayout.LayoutParams(1, dp(h)));
    }

    private TextView text(String s, int sp, int color) {
        TextView t = new TextView(this);
        t.setText(s);
        t.setTextSize(sp);
        t.setTextColor(color);
        t.setLineSpacing(0, 1.2f);
        t.setPadding(0, dp(4), 0, dp(4));
        return t;
    }

    private TextView heading(String s) {
        TextView t = text(s, 20, SKY);
        t.setTypeface(Typeface.SERIF, Typeface.BOLD);
        return t;
    }

    private GradientDrawable card(int color) {
        GradientDrawable g = new GradientDrawable();
        g.setColor(color);
        g.setCornerRadius(dp(14));
        g.setStroke(dp(1), Color.parseColor("#e3d5b8"));
        return g;
    }

    private Button button(String s, int color, View.OnClickListener click) {
        Button b = new Button(this);
        b.setText(s);
        b.setAllCaps(false);
        b.setTextSize(16);
        b.setTextColor(color == SAFFRON ? PINE : CREAM);
        GradientDrawable g = card(color);
        g.setStroke(0, 0);
        g.setCornerRadius(dp(24));
        b.setBackground(g);
        b.setMinHeight(dp(52));
        b.setOnClickListener(click);
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        lp.topMargin = dp(10);
        b.setLayoutParams(lp);
        b.setGravity(Gravity.CENTER);
        return b;
    }

    private EditText input(String hint) {
        EditText e = new EditText(this);
        e.setHint(hint);
        e.setTextColor(PINE);
        e.setInputType(InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_URI | InputType.TYPE_TEXT_FLAG_MULTI_LINE);
        e.setBackground(card(Color.WHITE));
        e.setPadding(dp(14), dp(12), dp(14), dp(12));
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(
            ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        lp.topMargin = dp(8);
        e.setLayoutParams(lp);
        return e;
    }
}
