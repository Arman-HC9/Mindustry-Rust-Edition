import java.io.*;
import java.nio.*;
import arc.struct.*;
import arc.util.io.*;

public class IoOracle{
    static String hex(byte[] b, int len){
        StringBuilder s = new StringBuilder();
        for(int i = 0; i < len; i++) s.append(String.format("%02x", b[i] & 0xff));
        return s.toString();
    }

    public static void main(String[] args) throws Exception{
        ByteArrayOutputStream bo = new ByteArrayOutputStream();
        Writes w = new Writes(new DataOutputStream(bo));
        w.l(-1234567890123L); w.i(0xdeadbeef); w.s(-2); w.b(200); w.bool(true); w.f(Float.intBitsToFloat(0x7fc00001)); w.f(-0.5f);
        w.d(Math.PI); w.str("héllo\u0000€\uD83D\uDE00"); w.b(new byte[]{1, 2, 3});
        byte[] bytes = bo.toByteArray();
        System.out.println("writes " + hex(bytes, bytes.length));
        Reads r = new Reads(new DataInputStream(new ByteArrayInputStream(bytes)));
        System.out.println("reads " + r.l() + " " + r.i() + " " + r.us() + " " + r.ub() + " " + r.bool() + " " + Float.floatToRawIntBits(r.f()) + " " + r.f() + " " + r.d() + " " + r.str().length() + " " + r.b() + " " + r.checkEOF() + " " + r.checkEOF() + " " + r.checkEOF());

        ByteBuffer buf = ByteBuffer.allocate(64);
        buf.order(ByteOrder.LITTLE_ENDIAN);
        ByteBufferOutput bbo = new ByteBufferOutput(buf);
        bbo.writeInt(0x01020304); bbo.writeShort(-3); bbo.writeFloat(Float.intBitsToFloat(0x7fc00001)); bbo.writeLong(42L); bbo.writeUTF("ab€"); bbo.writeBoolean(true);
        System.out.println("bbo " + buf.position() + " " + hex(buf.array(), buf.position()));
        buf.flip();
        ByteBufferInput bbi = new ByteBufferInput(buf);
        System.out.println("bbi " + bbi.readInt() + " " + bbi.readUnsignedShort() + " " + Float.floatToRawIntBits(bbi.readFloat()) + " " + bbi.readLong() + " " + bbi.readUnsignedShort() + " " + bbi.readByte() + " " + bbi.readByte() + " " + bbi.readUnsignedByte() + " " + bbi.readUnsignedByte() + " " + bbi.readUnsignedByte() + " " + bbi.readBoolean());
        ByteBuffer bb2 = ByteBuffer.allocate(16); new ByteBufferOutput(bb2).writeUTF("ab€"); bb2.flip();
        System.out.println("bbutf " + new ByteBufferInput(bb2).readUTF());

        LittleEndianInputStream le = new LittleEndianInputStream(new ByteArrayInputStream(new byte[]{1, 2, 3, 4, 5, 6, 7, 8, 9, 10, (byte)0xff, (byte)0xfe, 11}));
        System.out.println("le " + le.readInt() + " " + le.readShort() + " " + le.readUnsignedShort() + " " + le.readShort() + " " + le.readInt());

        CRC crc = new CRC();
        crc.update(bytes);
        System.out.println("crc " + crc.getDigest());

        CounterInputStream cin = new CounterInputStream(new ByteArrayInputStream(new byte[10]));
        cin.read(new byte[4]); cin.read(); cin.skip(3); cin.read(new byte[8]); cin.read(new byte[8]); cin.read();
        System.out.println("counter " + cin.count);

        String props = "# comment\n! other\nkey1 = value one\nkey2:value\\\n    continued\nkey\\ 3   spaced\n\\u0041B=\\u00e9\\t\\n\nempty\n  =novalue\nlast\\";
        ObjectMap<String, String> map = new ObjectMap<>();
        PropertiesUtils.load(map, new StringReader(props));
        Seq<String> keys = map.keys().toSeq().sort();
        for(String k : keys) System.out.println("prop [" + k + "]=[" + map.get(k).replace("\n", "\\n").replace("\t", "\\t").replace("\u0000", "\\0") + "]");

        OrderedMap<String, String> om = new OrderedMap<>();
        om.put("a b", " lead=x:y#!"); om.put("uni", "é€\\"); om.put("nl", "1\n2\r3\t4\f");
        ObjectMap<String, String> plain = new ObjectMap<>();
        plain.putAll(om);
        StringWriter sw = new StringWriter();
        PropertiesUtils.store(plain, sw, "Comment\nline2 € \r\n#x");
        System.out.println("store " + sw.toString().replace("\n", "|"));
        sw = new StringWriter();
        PropertiesUtils.store(plain, sw, null, true);
        System.out.println("storeu " + sw.toString().replace("\n", "|"));
    }
}
