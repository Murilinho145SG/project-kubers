package kubers.neoforge;

import java.io.IOException;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.file.Files;
import java.nio.file.Path;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.time.Duration;
import java.util.HexFormat;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Set;

/** Gets files that must match a checksum, from the launcher's own if it has them. */
final class Downloads {
    private final Set<Path> known = new LinkedHashSet<>();
    private final HttpClient client = HttpClient.newBuilder()
            .followRedirects(HttpClient.Redirect.NORMAL)
            .connectTimeout(Duration.ofSeconds(20))
            .build();

    /** @param classPath tells where the launcher keeps its libraries */
    Downloads(List<Path> classPath) {
        for (Path entry : classPath) {
            for (Path folder = entry.getParent(); folder != null; folder = folder.getParent()) {
                if (folder.endsWith("libraries")) {
                    known.add(folder);
                }
            }
        }
    }

    /**
     * Gets a file.
     *
     * @param path where it is in a folder of libraries
     */
    void get(URI address, String path, String algorithm, String checksum, Path target)
            throws IOException, InterruptedException {
        Files.createDirectories(target.getParent());
        for (Path folder : known) {
            Path there = folder.resolve(path);
            if (Files.isRegularFile(there) && checksum.equals(checksum(algorithm, Files.readAllBytes(there)))) {
                Files.copy(there, target);
                return;
            }
        }
        System.err.println("kubers: downloading " + target.getFileName());
        HttpRequest request =
                HttpRequest.newBuilder(address).timeout(Duration.ofMinutes(5)).build();
        HttpResponse<byte[]> response;
        try {
            response = client.send(request, HttpResponse.BodyHandlers.ofByteArray());
        } catch (IOException error) {
            throw new IOException("cannot download " + address, error);
        }
        if (response.statusCode() != 200) {
            throw new IOException("cannot download " + address + ": error " + response.statusCode());
        }
        if (!checksum.equals(checksum(algorithm, response.body()))) {
            throw new IOException(address + " is not the file it should be");
        }
        Files.write(target, response.body());
    }

    private static String checksum(String algorithm, byte[] bytes) {
        try {
            return HexFormat.of().formatHex(MessageDigest.getInstance(algorithm).digest(bytes));
        } catch (NoSuchAlgorithmException error) {
            throw new IllegalStateException(error);
        }
    }
}
