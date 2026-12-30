package app.sasco;

import android.content.Context;
import android.media.AudioDeviceCallback;
import android.media.AudioDeviceInfo;
import android.media.AudioManager;
import android.os.Build;
import java.util.ArrayList;
import java.util.List;
import java.util.function.Consumer;

/**
 * Where the voices come out while the microphone is on. Android treats that time as a phone call,
 * and some phones then use the earpiece.
 */
class SoundOutput extends AudioDeviceCallback {
    /** The names that the page knows, from the one to use first to the last. */
    private static final List<String> KINDS = List.of("bluetooth", "headset", "speaker", "earpiece");

    private final AudioManager audio;
    private final Consumer<List<String>> onChange;
    private boolean inUse;

    /** `onChange` gets the outputs that the phone has now, and again when one is plugged or unplugged. */
    SoundOutput(Context context, Consumer<List<String>> onChange) {
        audio = context.getSystemService(AudioManager.class);
        this.onChange = onChange;
        audio.registerAudioDeviceCallback(this, null);
    }

    @Override
    public void onAudioDevicesAdded(AudioDeviceInfo[] added) {
        onChange.accept(kinds());
    }

    @Override
    public void onAudioDevicesRemoved(AudioDeviceInfo[] removed) {
        onChange.accept(kinds());
    }

    void use(String kind) {
        inUse = true;
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) {
            audio.setSpeakerphoneOn(kind.equals("speaker"));
            if (kind.equals("bluetooth")) audio.startBluetoothSco();
            else audio.stopBluetoothSco();
            return;
        }
        AudioDeviceInfo device = find(kind);
        if (device != null) audio.setCommunicationDevice(device);
    }

    /** The microphone is off, so Android chooses again, as for any video. */
    void release() {
        if (!inUse) return;
        inUse = false;
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            audio.clearCommunicationDevice();
        } else {
            audio.setSpeakerphoneOn(false);
            audio.stopBluetoothSco();
        }
    }

    /**
     * With the microphone on, the volume keys change only the volume of calls, but the page may
     * play in the one of media. One press moves calls much more than media, so calls follow it.
     * Returns false when the keys already do the right thing.
     */
    boolean changeVolume(int direction) {
        if (!inUse) return false;
        audio.adjustStreamVolume(AudioManager.STREAM_MUSIC, direction, AudioManager.FLAG_SHOW_UI);
        float level = (float) audio.getStreamVolume(AudioManager.STREAM_MUSIC) / audio.getStreamMaxVolume(AudioManager.STREAM_MUSIC);
        int calls = (int) Math.ceil(level * audio.getStreamMaxVolume(AudioManager.STREAM_VOICE_CALL));
        audio.setStreamVolume(AudioManager.STREAM_VOICE_CALL, Math.max(calls, audio.getStreamMinVolume(AudioManager.STREAM_VOICE_CALL)), 0);
        return true;
    }

    void close() {
        release();
        audio.unregisterAudioDeviceCallback(this);
    }

    private AudioDeviceInfo find(String kind) {
        List<AudioDeviceInfo> devices = Build.VERSION.SDK_INT >= Build.VERSION_CODES.S
                ? audio.getAvailableCommunicationDevices()
                : List.of(audio.getDevices(AudioManager.GET_DEVICES_OUTPUTS));
        for (AudioDeviceInfo device : devices) {
            if (kind.equals(kindOf(device))) return device;
        }
        return null;
    }

    private List<String> kinds() {
        List<String> found = new ArrayList<>(KINDS);
        found.removeIf(kind -> find(kind) == null);
        return found;
    }

    private static String kindOf(AudioDeviceInfo device) {
        return switch (device.getType()) {
            case AudioDeviceInfo.TYPE_BLUETOOTH_SCO, AudioDeviceInfo.TYPE_BLE_HEADSET,
                    AudioDeviceInfo.TYPE_HEARING_AID -> "bluetooth";
            case AudioDeviceInfo.TYPE_WIRED_HEADSET, AudioDeviceInfo.TYPE_WIRED_HEADPHONES,
                    AudioDeviceInfo.TYPE_USB_HEADSET -> "headset";
            case AudioDeviceInfo.TYPE_BUILTIN_SPEAKER -> "speaker";
            case AudioDeviceInfo.TYPE_BUILTIN_EARPIECE -> "earpiece";
            default -> "";
        };
    }
}
