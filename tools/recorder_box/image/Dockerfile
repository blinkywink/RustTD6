FROM debian:trixie
ENV DEBIAN_FRONTEND=noninteractive
RUN sed -i 's/Components: main/Components: main contrib non-free non-free-firmware/' /etc/apt/sources.list.d/debian.sources \
 && dpkg --add-architecture i386 && apt-get update \
 && echo steam steam/question select "I AGREE" | debconf-set-selections \
 && echo steam steam/license note '' | debconf-set-selections \
 && apt-get install -y --no-install-recommends steam-installer steam-libs-amd64 steam-libs-i386 \
    mesa-vulkan-drivers mesa-vulkan-drivers:i386 libgl1-mesa-dri libgl1-mesa-dri:i386 libglx-mesa0:i386 \
    xvfb x11vnc novnc websockify openbox xterm dbus-x11 ca-certificates curl procps python3 xdotool \
    libvulkan1 libvulkan1:i386 vulkan-tools pciutils fonts-dejavu-core locales \
 && sed -i 's/# en_US.UTF-8/en_US.UTF-8/' /etc/locale.gen && locale-gen \
 && groupadd -g 4990 render2 && useradd -m -u 1000 -G video,render2 steam \
 && rm -rf /var/lib/apt/lists/*
COPY start.sh /start.sh
RUN chmod +x /start.sh
ENV LANG=en_US.UTF-8 DISPLAY=:1
EXPOSE 6080
CMD ["/start.sh"]
