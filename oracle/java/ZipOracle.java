import java.io.*;
import java.util.zip.*;
import arc.util.io.*;

public class ZipOracle{
    static String hex(byte[] b){
        StringBuilder s = new StringBuilder();
        for(byte x : b) s.append(String.format("%02x", x & 0xff));
        return s.toString();
    }

    public static void main(String[] args) throws Exception{
        byte[] data = new byte[20000];
        for(int i = 0; i < data.length; i++) data[i] = (byte)(i * 7 % 251);
        int[] chunks = {333, 1, 4096, 20000};
        for(int chunk : chunks){
            ByteArrayOutputStream bo = new ByteArrayOutputStream();
            DeflaterOutputStream d = new DeflaterOutputStream(bo);
            for(int i = 0; i < data.length; i += chunk){ d.write(data, i, Math.min(chunk, data.length - i)); d.flush(); }
            d.close();
            System.out.println("chunk" + chunk + " " + hex(bo.toByteArray()));
        }
        // Text-like data through FastDeflaterOutputStream + DataOutputStream (as SaveIO does)
        ByteArrayOutputStream bo = new ByteArrayOutputStream();
        DataOutputStream out = new DataOutputStream(new FastDeflaterOutputStream(bo));
        for(int i = 0; i < 3000; i++){ out.writeInt(i * 31); out.writeUTF("tile" + (i % 17)); out.writeShort(i); out.writeByte(i % 3); }
        out.close();
        System.out.println("fast " + hex(bo.toByteArray()));
        CRC32 crc = new CRC32(); crc.update(data);
        System.out.println("crc32 " + crc.getValue());
    }
}
