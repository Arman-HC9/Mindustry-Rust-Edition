import arc.input.*;
import mindustry.input.*;

/** Binding: KeyBind.all in order with name, category and default value. */
public class BindingOracle{
    public static void main(String[] args){
        Binding.init();
        for(KeyBind k : KeyBind.all){
            String v = k.defaultValue instanceof KeyBind.Axis a ? (a.key != null ? "key:" + a.key.name() : "axis:" + a.min.name() + "," + a.max.name()) : k.defaultValue instanceof KeyCode c ? "code:" + c.name() : String.valueOf(k.defaultValue);
            System.out.println(k.name + " " + k.category + " " + v);
        }
    }
}
