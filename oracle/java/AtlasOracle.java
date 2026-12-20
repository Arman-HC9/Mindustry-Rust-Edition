import arc.files.*;
import arc.graphics.g2d.TextureAtlas.*;
import arc.graphics.g2d.TextureAtlas.TextureAtlasData.*;
import arc.util.io.*;
import java.io.*;

public class AtlasOracle{
    public static void main(String[] args) throws Exception{
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        Writes w = new Writes(new DataOutputStream(bytes));
        for(byte b : TextureAtlasData.formatHeader) w.b(b);
        w.b(0);
        String[][] pages = {{"sprites.png", "3", "4"}, {"sprites2.png", "1", "0"}};
        int n = 0;
        for(String[] page : pages){
            w.b(1); // EOF check byte (TexturePacker)
            w.str(page[0]);
            w.s(2048); w.s(1024);
            w.b(Integer.parseInt(page[1])); w.b(Integer.parseInt(page[2]));
            w.b(0); w.b(2);
            int rects = page[0].equals("sprites.png") ? 3 : 2;
            w.i(rects);
            for(int i = 0; i < rects; i++, n++){
                w.str("region-" + n);
                w.s(n * 10); w.s(n * 7); w.s(16 + n); w.s(32 - n);
                w.bool(n % 2 == 0);
                if(n % 2 == 0){ w.s(n); w.s(n + 1); w.s(40); w.s(41); }
                w.bool(n == 1);
                if(n == 1){ w.s(1); w.s(2); w.s(3); w.s(4); }
                w.bool(n == 3);
                if(n == 3){ w.s(5); w.s(6); w.s(7); w.s(8); }
            }
        }
        w.close();
        byte[] data = bytes.toByteArray();
        StringBuilder hex = new StringBuilder();
        for(byte b : data) hex.append(String.format("%02x", b));
        System.out.println(hex);

        File f = File.createTempFile("oracle", ".aatls");
        f.deleteOnExit();
        try(FileOutputStream out = new FileOutputStream(f)){ out.write(data); }
        for(boolean flip : new boolean[]{false, true}){
            TextureAtlasData d = new TextureAtlasData(new Fi(f), new Fi("imgdir"), flip);
            for(AtlasPage p : d.getPages()){
                System.out.println("page " + p.textureFile.path() + " " + p.width + "x" + p.height + " mip=" + p.useMipMaps + " " + p.minFilter + " " + p.magFilter + " " + p.uWrap + " " + p.vWrap);
            }
            for(Region r : d.getRegions()){
                System.out.println("region " + r.name + " page=" + d.getPages().indexOf(r.page, true) + " " + r.left + "," + r.top + " " + r.width + "x" + r.height
                + " off=" + r.offsetX + "," + r.offsetY + " orig=" + r.originalWidth + "x" + r.originalHeight + " flip=" + r.flip
                + " splits=" + java.util.Arrays.toString(r.splits) + " pads=" + java.util.Arrays.toString(r.pads));
            }
        }
        try{
            new TextureAtlasData(new Fi("does-not-exist.aatls"), new Fi("."), false);
        }catch(Exception e){
            System.out.println("ERR " + e.getMessage());
        }
    }
}
