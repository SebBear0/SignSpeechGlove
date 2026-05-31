# Distributed under the OSI-approved BSD 3-Clause License.  See accompanying
# file LICENSE.rst or https://cmake.org/licensing for details.

cmake_minimum_required(VERSION ${CMAKE_VERSION}) # this file comes with cmake

# If CMAKE_DISABLE_SOURCE_CHANGES is set to true and the source directory is an
# existing directory in our source tree, calling file(MAKE_DIRECTORY) on it
# would cause a fatal error, even though it would be a no-op.
if(NOT EXISTS "/home/seb/projects/rpi_hand/target/debug/build/espeak-rs-sys-32c09c01c3d79b8d/out/build/_deps/sonic-git-src")
  file(MAKE_DIRECTORY "/home/seb/projects/rpi_hand/target/debug/build/espeak-rs-sys-32c09c01c3d79b8d/out/build/_deps/sonic-git-src")
endif()
file(MAKE_DIRECTORY
  "/home/seb/projects/rpi_hand/target/debug/build/espeak-rs-sys-32c09c01c3d79b8d/out/build/_deps/sonic-git-build"
  "/home/seb/projects/rpi_hand/target/debug/build/espeak-rs-sys-32c09c01c3d79b8d/out/build/_deps/sonic-git-subbuild/sonic-git-populate-prefix"
  "/home/seb/projects/rpi_hand/target/debug/build/espeak-rs-sys-32c09c01c3d79b8d/out/build/_deps/sonic-git-subbuild/sonic-git-populate-prefix/tmp"
  "/home/seb/projects/rpi_hand/target/debug/build/espeak-rs-sys-32c09c01c3d79b8d/out/build/_deps/sonic-git-subbuild/sonic-git-populate-prefix/src/sonic-git-populate-stamp"
  "/home/seb/projects/rpi_hand/target/debug/build/espeak-rs-sys-32c09c01c3d79b8d/out/build/_deps/sonic-git-subbuild/sonic-git-populate-prefix/src"
  "/home/seb/projects/rpi_hand/target/debug/build/espeak-rs-sys-32c09c01c3d79b8d/out/build/_deps/sonic-git-subbuild/sonic-git-populate-prefix/src/sonic-git-populate-stamp"
)

set(configSubDirs )
foreach(subDir IN LISTS configSubDirs)
    file(MAKE_DIRECTORY "/home/seb/projects/rpi_hand/target/debug/build/espeak-rs-sys-32c09c01c3d79b8d/out/build/_deps/sonic-git-subbuild/sonic-git-populate-prefix/src/sonic-git-populate-stamp/${subDir}")
endforeach()
if(cfgdir)
  file(MAKE_DIRECTORY "/home/seb/projects/rpi_hand/target/debug/build/espeak-rs-sys-32c09c01c3d79b8d/out/build/_deps/sonic-git-subbuild/sonic-git-populate-prefix/src/sonic-git-populate-stamp${cfgdir}") # cfgdir has leading slash
endif()
