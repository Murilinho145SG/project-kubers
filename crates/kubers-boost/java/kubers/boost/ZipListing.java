package kubers.boost;

import java.lang.ref.SoftReference;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.Enumeration;
import java.util.Iterator;
import java.util.List;
import java.util.Map;
import java.util.WeakHashMap;
import java.util.zip.ZipEntry;
import java.util.zip.ZipFile;

/** The files of a zip, sorted by name so that those of one folder are found at once. */
public final class ZipListing {
    /** Dropped with the zip, or when memory runs short. */
    private static final Map<ZipFile, SoftReference<ZipListing>> LISTINGS = new WeakHashMap<>();

    /** A file's name, and its place in the zip. */
    private record Entry(String name, int place) {}

    private final Entry[] sorted;

    private ZipListing(ZipFile zip) {
        List<Entry> entries = new ArrayList<>(zip.size());
        Iterator<? extends ZipEntry> all = zip.entries().asIterator();
        while (all.hasNext()) {
            ZipEntry entry = all.next();
            if (!entry.isDirectory()) {
                entries.add(new Entry(entry.getName(), entries.size()));
            }
        }
        sorted = entries.toArray(Entry[]::new);
        Arrays.sort(sorted, (a, b) -> a.name.compareTo(b.name));
    }

    /** The folder {@code listResources} looks in, as it writes it. */
    public static String folder(String type, String namespace, String path) {
        return type + "/" + namespace + "/" + path + "/";
    }

    /** Stands in for {@link ZipFile#entries}, with only the files under {@code folder}. */
    public static Enumeration<? extends ZipEntry> entries(ZipFile zip, String folder) {
        Iterator<Entry> found = of(zip).under(folder).iterator();
        return new Enumeration<ZipEntry>() {
            @Override
            public boolean hasMoreElements() {
                return found.hasNext();
            }

            @Override
            public ZipEntry nextElement() {
                return zip.getEntry(found.next().name);
            }
        };
    }

    private static ZipListing of(ZipFile zip) {
        // Zips are listed one at a time by each thread, but different ones side by side.
        synchronized (zip) {
            ZipListing listing;
            synchronized (LISTINGS) {
                SoftReference<ZipListing> known = LISTINGS.get(zip);
                listing = known == null ? null : known.get();
            }
            if (listing == null) {
                listing = new ZipListing(zip);
                synchronized (LISTINGS) {
                    LISTINGS.put(zip, new SoftReference<>(listing));
                }
            }
            return listing;
        }
    }

    private List<Entry> under(String folder) {
        int start = 0;
        int end = sorted.length;
        while (start < end) {
            int middle = (start + end) >>> 1;
            if (sorted[middle].name.compareTo(folder) < 0) {
                start = middle + 1;
            } else {
                end = middle;
            }
        }
        while (end < sorted.length && sorted[end].name.startsWith(folder)) {
            end++;
        }
        if (start == end) {
            return Collections.emptyList();
        }
        // In the zip's own order, which is the one the game would have seen.
        List<Entry> found = new ArrayList<>(Arrays.asList(sorted).subList(start, end));
        found.sort((a, b) -> Integer.compare(a.place, b.place));
        return found;
    }
}
