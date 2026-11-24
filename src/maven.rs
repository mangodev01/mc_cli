//<project
//	xsi:schemaLocation="http://maven.apache.org/POM/4.0.0 http://maven.apache.org/xsd/maven-4.0.0.xsd"
//>
//	<modelVersion>4.0.0</modelVersion>
//	<groupId>com.github.chocohead</groupId>
//	<artifactId>rift</artifactId>
//	<version>v1.0.4-77</version>
//	<name>Chocohead/Rift</name>
//	<description>
//A lightweight mod loader and API for Minecraft 1.13
//</description>
//	<url>https://github.com/Chocohead/Rift</url>
//	<inceptionYear>2018</inceptionYear>
//	<licenses>
//		<license>
//			<name>MIT License</name>
//			<url>https://api.github.com/licenses/mit</url>
//			<distribution>repo</distribution>
//		</license>
//	</licenses>
//	<developers>
//		<developer>
//			<id>Chocohead</id>
//			<name/>
//			<email/>
//		</developer>
//	</developers>
//	<scm>
//		<connection>scm:git://github.com/Chocohead/Rift.git</connection>
//		<developerConnection>scm:git://github.com/Chocohead/Rift.git</developerConnection>
//		<url>git://github.com/Chocohead/Rift.git</url>
//	</scm>
//	<dependencies>
//		<dependency>
//			<groupId>org.dimdev</groupId>
//			<artifactId>mixin</artifactId>
//			<version>0.7.11-SNAPSHOT</version>
//			<scope>runtime</scope>
//			<exclusions>
//				<exclusion>
//					<artifactId>*</artifactId>
//					<groupId>*</groupId>
//				</exclusion>
//			</exclusions>
//		</dependency>
//		<dependency>
//			<groupId>net.minecraft</groupId>
//			<artifactId>launchwrapper</artifactId>
//			<version>1.12</version>
//			<scope>runtime</scope>
//			<exclusions>
//				<exclusion>
//					<artifactId>*</artifactId>
//					<groupId>*</groupId>
//				</exclusion>
//			</exclusions>
//		</dependency>
//		<dependency>
//			<groupId>org.ow2.asm</groupId>
//			<artifactId>asm</artifactId>
//			<version>6.2</version>
//			<scope>runtime</scope>
//		</dependency>
//		<dependency>
//			<groupId>org.ow2.asm</groupId>
//			<artifactId>asm-commons</artifactId>
//			<version>6.2</version>
//			<scope>runtime</scope>
//		</dependency>
//	</dependencies>
//</project>

use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
#[allow(non_snake_case)]
pub struct MavenMetadataVersioning {
    pub snapshot: Option<MavenMetadataSnapshot>,
    pub versions: Option<MavenMetadataVersions>,
    pub lastUpdated: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
#[allow(non_snake_case)]
pub struct MavenMetadataVersions {
    pub version: Vec<String>,
}

#[derive(Deserialize, Debug, Clone)]
#[allow(non_snake_case)]
pub struct MavenMetadataSnapshot {
    pub timestamp: String,
    pub buildNumber: i32,
}

#[derive(Deserialize, Debug, Clone)]
#[allow(non_snake_case)]
pub struct MavenMetadataRoot {
    pub groupId: String,
    pub artifactId: String,
    pub version: Option<String>,
    pub versioning: MavenMetadataVersioning,
}

#[derive(Deserialize, Debug, Clone)]
#[allow(non_snake_case)]
pub struct MavenPomDependency {
    pub groupId: String,
    pub artifactId: String,
    pub version: String,
}

impl MavenPomDependency {
	pub fn coord(&self) -> String {
		format!("{}:{}:{}", self.groupId, self.artifactId, self.version)
	}
}

#[derive(Deserialize, Debug, Clone)]
#[allow(non_snake_case)]
pub struct MavenPomDependencies {
    pub dependency: Vec<MavenPomDependency>,
}

#[derive(Deserialize, Debug, Clone)]
#[allow(non_snake_case)]
pub struct MavenPomProject {
    pub modelVersion: String,
    pub groupId: String,
    pub artifactId: String,
    pub version: String,
    pub name: String,
    pub description: String,
    pub url: String,
    pub inceptionYear: String,
    pub dependencies: MavenPomDependencies,
}
