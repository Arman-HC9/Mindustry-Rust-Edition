import arc.assets.*;
import arc.assets.loaders.*;
import arc.files.*;
import arc.struct.*;
import arc.util.*;

public class AssetsOracle{
    static class TA implements Disposable{
        String name;
        TA(String name){ this.name = name; }
        @Override public void dispose(){ System.out.println("dispose " + name); }
    }
    static class TB{}
    static class TC{}
    static class TD{}

    static FileHandleResolver resolver = name -> new Fi("res/" + name);

    static Seq<AssetDescriptor> deps(Object... args){
        Seq<AssetDescriptor> s = new Seq<>();
        for(int i = 0; i < args.length; i += 2) s.add(new AssetDescriptor((String)args[i], (Class)args[i + 1]));
        return s;
    }

    public static void main(String[] args){
        Log.logger = (level, text) -> {};
        arc.Core.files = new arc.mock.MockFiles();
        AssetManager m = new AssetManager(resolver, false);
        m.setLoader(TA.class, new SynchronousAssetLoader<TA, AssetLoaderParameters<TA>>(resolver){
            @Override
            public TA load(AssetManager am, String fileName, Fi file, AssetLoaderParameters<TA> p){
                System.out.println("A.load " + fileName + " " + file.path() + " " + am.isLoaded("b1") + " " + am.isLoaded("c1"));
                if(fileName.equals("bad")) throw new RuntimeException("boom");
                return new TA(fileName);
            }
            @Override
            public Seq<AssetDescriptor> getDependencies(String fileName, Fi file, AssetLoaderParameters<TA> p){
                System.out.println("A.deps " + fileName);
                if(fileName.equals("a1")) return deps("b1", TB.class, "c1", TC.class, "b1", TB.class);
                if(fileName.equals("a2")) return deps("c1", TC.class);
                return null;
            }
        });
        AsynchronousAssetLoader<TB, AssetLoaderParameters<TB>> bl = new AsynchronousAssetLoader<TB, AssetLoaderParameters<TB>>(resolver){
            @Override
            public void loadAsync(AssetManager am, String fileName, Fi file, AssetLoaderParameters<TB> p){
                System.out.println("B.async " + fileName);
                if(fileName.equals("badb")) throw new RuntimeException("async boom");
            }
            @Override
            public TB loadSync(AssetManager am, String fileName, Fi file, AssetLoaderParameters<TB> p){
                System.out.println("B.sync " + fileName);
                return new TB();
            }
            @Override
            public Seq<AssetDescriptor> getDependencies(String fileName, Fi file, AssetLoaderParameters<TB> p){
                System.out.println("B.deps " + fileName);
                if(fileName.equals("b1")) return deps("c2", TC.class);
                return null;
            }
        };
        m.setLoader(TB.class, bl);
        AsynchronousAssetLoader<TC, AssetLoaderParameters<TC>> cl = new AsynchronousAssetLoader<TC, AssetLoaderParameters<TC>>(resolver){
            @Override
            public void loadAsync(AssetManager am, String fileName, Fi file, AssetLoaderParameters<TC> p){
                System.out.println("C.async " + fileName);
            }
            @Override
            public TC loadSync(AssetManager am, String fileName, Fi file, AssetLoaderParameters<TC> p){
                System.out.println("C.sync " + fileName);
                return new TC();
            }
            @Override
            public Seq<AssetDescriptor> getDependencies(String fileName, Fi file, AssetLoaderParameters<TC> p){
                return null;
            }
        };
        m.setLoader(TC.class, cl);
        m.setLoader(TC.class, ".special", new AsynchronousAssetLoader<TC, AssetLoaderParameters<TC>>(resolver){
            @Override
            public void loadAsync(AssetManager am, String fileName, Fi file, AssetLoaderParameters<TC> p){
                System.out.println("special.async " + fileName);
            }
            @Override
            public TC loadSync(AssetManager am, String fileName, Fi file, AssetLoaderParameters<TC> p){
                System.out.println("special.sync " + fileName);
                return new TC();
            }
            @Override
            public Seq<AssetDescriptor> getDependencies(String fileName, Fi file, AssetLoaderParameters<TC> p){
                return null;
            }
        });

        m.load("a1", TA.class).loaded = t -> System.out.println("loaded a1");
        m.load("b2", TB.class);
        m.load("c1", TC.class, new AssetLoaderParameters<>((am, name, type) -> System.out.println("callback " + name + " " + type.getSimpleName())));
        m.load("x.special", TC.class);
        m.load("a2", TA.class);
        System.out.println("progress " + m.getProgress() + " queued " + m.getQueuedAssets() + " contains " + m.contains("b2") + " " + m.contains("zz"));
        int updates = 0;
        while(!m.update()) updates++;
        System.out.println("progress " + m.getProgress() + " loaded " + m.getLoadedAssets() + " finished " + m.isFinished());
        System.out.print(m.getDiagnostics());
        System.out.println("names " + m.getAssetNames() + " deps " + m.getDependencies("a1") + " type " + m.getAssetType("c2").getSimpleName());
        System.out.println("refs " + m.getReferenceCount("c1") + " " + m.getReferenceCount("b1") + " " + m.getReferenceCount("c2"));
        System.out.println("get " + ((TA)m.get("a1")).name + " " + (m.getOrNull("a1", TB.class) == null) + " " + m.isLoaded("a1", TA.class) + " " + m.isLoaded("a1", TB.class));
        try{
            m.load("a1", TB.class);
        }catch(Exception e){
            System.out.println("ex " + e.getMessage());
        }
        try{
            m.get("nope");
        }catch(Exception e){
            System.out.println("ex " + e.getMessage());
        }

        m.unload("a1");
        System.out.print(m.getDiagnostics());
        System.out.println("--");

        //errors
        m.setErrorListener((desc, t) -> System.out.println("listener " + desc.fileName + " " + t.getMessage()));
        m.load("bad", TA.class).errored = t -> System.out.println("errored " + t.getClass().getSimpleName() + " " + t.getMessage());
        m.finishLoading();
        m.load("badb", TB.class).errored = t -> System.out.println("errored " + t.getClass().getSimpleName() + " " + t.getMessage());
        m.finishLoading();
        m.loadRun("run", TD.class, () -> System.out.println("run async"), () -> System.out.println("run sync"));
        m.finishLoading();
        System.out.println("run loaded " + m.isLoaded("run"));
        try{
            m.loadRun("run2", TD.class, () -> {});
        }catch(IllegalArgumentException e){
            System.out.println("ex " + e.getMessage());
        }
        System.out.print(m.getDiagnostics());
        m.clear();
        System.out.println("cleared " + m.getLoadedAssets());
        System.exit(0);
    }
}
