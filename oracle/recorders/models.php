<?php
// Describes the test models of doctrine/phpcr-odm for tests/support/models.rs:
// the kind, parent, interfaces and file of each class, its own properties
// (type, default, visibility) and methods, and the mapping attributes
// (newInstance()'s public properties). The Rust tests declare the classes and
// attributes from it.
//
// Upstream: tests/Doctrine/Tests/Models, tests/Doctrine/Tests/ODM/PHPCR

ini_set('display_errors', 'stderr');
error_reporting(E_ALL & ~E_DEPRECATED);
$loader = require '/opt/oracle/vendor/autoload.php';

use Doctrine\ODM\PHPCR\Mapping\MappingAttribute;

$tests = realpath(__DIR__ . '/../../upstream/doctrine/phpcr-odm/tests');
$loader->setPsr4('Doctrine\\Tests\\', "$tests/Doctrine/Tests/");

function attributes(array $reflectionAttributes): array
{
    $out = [];
    foreach ($reflectionAttributes as $attribute) {
        if (is_subclass_of($attribute->getName(), MappingAttribute::class)) {
            $values = get_object_vars($attribute->newInstance());
            $out[] = [substr(strrchr($attribute->getName(), '\\'), 1), (object) array_filter($values, static fn ($value) => null !== $value)];
        }
    }

    return $out;
}

function visibility(ReflectionProperty|ReflectionMethod $member): string
{
    return $member->isPrivate() ? 'private' : ($member->isProtected() ? 'protected' : 'public');
}

function describe(ReflectionClass $class, string $tests): array
{
    $defaults = $class->getDefaultProperties();
    $properties = [];
    foreach ($class->getProperties() as $property) {
        if ($property->class !== $class->name) {
            continue;
        }
        $type = $property->getType();
        $properties[] = array_filter([
            'name' => $property->name,
            'visibility' => visibility($property),
            'static' => $property->isStatic(),
            'type' => null === $type ? null : [(string) ($type instanceof ReflectionNamedType ? $type->getName() : $type), $type->allowsNull()],
            // In a list, as `null` is a default too.
            'default' => $property->hasDefaultValue() ? [$defaults[$property->name] ?? null] : null,
            'attributes' => attributes($property->getAttributes()),
        ]);
    }
    $methods = [];
    foreach ($class->getMethods() as $method) {
        if ($method->class === $class->name) {
            $methods[] = array_filter([
                'name' => $method->name,
                'visibility' => visibility($method),
                'static' => $method->isStatic(),
                'required' => $method->getNumberOfRequiredParameters(),
                'attributes' => attributes($method->getAttributes()),
            ]);
        }
    }
    $parent = $class->getParentClass();
    $interfaces = $class->getInterfaceNames();
    if ($parent) {
        $interfaces = array_values(array_diff($interfaces, $parent->getInterfaceNames()));
    }

    return array_filter([
        'name' => $class->name,
        'file' => str_replace("$tests/", '', $class->getFileName()),
        'interface' => $class->isInterface(),
        'abstract' => !$class->isInterface() && $class->isAbstract(),
        'parent' => $parent ? $parent->name : null,
        'interfaces' => $interfaces,
        'attributes' => attributes($class->getAttributes()),
        'properties' => $properties,
        'methods' => $methods,
    ]);
}

$files = new RegexIterator(new RecursiveIteratorIterator(new RecursiveDirectoryIterator("$tests/Doctrine")), '/\.php$/');
$files = array_map(strval(...), iterator_to_array($files, false));
sort($files);
foreach ($files as $file) {
    if (!str_contains($file, '/Model/php/')) {
        require_once $file;
    }
}
$out = [];
foreach ([...get_declared_interfaces(), ...get_declared_classes()] as $name) {
    $class = new ReflectionClass($name);
    if (!str_starts_with((string) $class->getFileName(), $tests)
        || $class->isAnonymous()
        || $class->isSubclassOf(PHPUnit\Framework\TestCase::class)
    ) {
        continue;
    }
    $out[$name] = describe($class, $tests);
}
ksort($out);

$lines = array_map(
    static fn (array $class) => json_encode($class, JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR),
    array_values($out),
);
echo "[\n", implode(",\n", $lines), "\n]\n";
