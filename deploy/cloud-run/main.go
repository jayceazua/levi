package main

import (
	"log"
	"net/http"
	"os"
	"path/filepath"
	"strings"
)

const (
	defaultPort = "8080"
	publicRoot  = "public"
)

func main() {
	listenPort := os.Getenv("PORT")
	if listenPort == "" {
		listenPort = defaultPort
	}

	staticFileServer := http.FileServer(http.Dir(publicRoot))

	http.HandleFunc("/", func(writer http.ResponseWriter, request *http.Request) {
		writer.Header().Set("X-Content-Type-Options", "nosniff")
		writer.Header().Set("X-Frame-Options", "DENY")
		writer.Header().Set("Referrer-Policy", "no-referrer")
		writer.Header().Set(
			"Content-Security-Policy",
			"default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'none'; base-uri 'self'; frame-ancestors 'none';",
		)

		cleanedPath := filepath.Clean(request.URL.Path)
		isDownload := strings.HasPrefix(cleanedPath, "/downloads/")
		if strings.HasPrefix(cleanedPath, "/assets/") {
			writer.Header().Set("Cache-Control", "public, max-age=31536000, immutable")
		} else if isDownload && !strings.HasSuffix(cleanedPath, ".json") {
			writer.Header().Set("Cache-Control", "public, max-age=3600")
			writer.Header().Set(
				"Content-Disposition",
				`attachment; filename="`+filepath.Base(cleanedPath)+`"`,
			)
		} else {
			writer.Header().Set("Cache-Control", "no-store, max-age=0")
		}

		targetPath := filepath.Join(publicRoot, strings.TrimPrefix(cleanedPath, "/"))
		fileInfo, statErr := os.Stat(targetPath)
		if statErr == nil && !fileInfo.IsDir() {
			staticFileServer.ServeHTTP(writer, request)
			return
		}

		if isDownload {
			http.NotFound(writer, request)
			return
		}

		writer.Header().Set("Cache-Control", "no-store, max-age=0")
		http.ServeFile(writer, request, filepath.Join(publicRoot, "index.html"))
	})

	log.Printf("Serving Levi public preview from %s on :%s", publicRoot, listenPort)
	log.Fatal(http.ListenAndServe(":"+listenPort, nil))
}
