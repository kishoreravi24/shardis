import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.HashMap;
import java.util.Map;
import java.util.TreeMap;

public class Ring {
    private TreeMap<Long, String> ring = new TreeMap<>();
    private int virtualNode;

    public Ring(int virtualNode) {
        this.virtualNode = virtualNode;
    }

    public void addShard(String name) {
        for(int i=0;i<virtualNode;i++) {
            String label = name + "#" + i;
            Long position = hash(label);
            ring.put(position, name);
        }
    }

    public String whichShard(String name) {
        if(ring.isEmpty()) throw new IllegalArgumentException();
        Map.Entry<Long, String> entry = ring.ceilingEntry(hash(name));
        if(entry == null) {
            entry = ring.firstEntry();
        }
        return entry.getValue();
    }

    private static long hash(String s){
        try {
            MessageDigest mdigest = MessageDigest.getInstance("MD5");
            byte[] digest = mdigest.digest(s.getBytes(StandardCharsets.UTF_8));
            long data = ByteBuffer.wrap(digest,0,8).getLong();
            return data;
        } catch (NoSuchAlgorithmException e) {
            throw new IllegalStateException("MD5 algorithm not available!", e);
        }
    }

    public static void distribution(int vNodes) {
        Ring ringObj = new Ring(vNodes); // Default 3 of virtual node
        ringObj.addShard("shard-0");
        ringObj.addShard("shard-1");
        ringObj.addShard("shard-2");


        // System.out.println(ringObj.whichShard("user:42"));
        HashMap<String,Integer> counts = new HashMap<>();
        for(int i=0;i<100_000;i++) {
            String shard = ringObj.whichShard("user:"+i);
            if(counts.get(shard) == null) {
                counts.put(shard,1);
            }else{
                counts.put(shard,counts.get(shard)+1);
            }
        }

        counts.forEach((k,v) -> {
            System.out.println("Shards: "+ k + " Count: "+ v);
        });
    }

    public static void main(String[] args) {
        distribution(100);
    }
}
