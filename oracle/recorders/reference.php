<?php

// The nodes of the query builder with their factory methods and doc
// comments: what DumpQueryBuilderReferenceCommand reads by reflection.
// scripts/reference.py makes src/query/builder/reference.rs of it.

require '/opt/oracle/vendor/autoload.php';

use Doctrine\ODM\PHPCR\Query\Builder\AbstractNode;
use Doctrine\ODM\PHPCR\Tools\Console\Command\DumpQueryBuilderReferenceCommand;
use Symfony\Component\Console\Tester\CommandTester;

$command = new DumpQueryBuilderReferenceCommand();
$map = (fn () => $this->buildMap())->call($command)['nodeMap'];

$factoryMethods = [];
foreach (glob('/opt/oracle/vendor/doctrine/phpcr-odm/lib/Doctrine/ODM/PHPCR/Query/Builder/*.php') as $file) {
    $class = DumpQueryBuilderReferenceCommand::QB_NS.'\\'.basename($file, '.php');
    if (!class_exists($class) || !is_subclass_of($class, AbstractNode::class)) {
        continue;
    }
    $refl = new ReflectionClass($class);
    $methods = [];
    foreach ($refl->getMethods() as $method) {
        if (str_contains((string) $method->getDocComment(), '@factoryMethod')) {
            $methods[] = $method->name;
        }
    }
    $factoryMethods[$refl->getShortName()] = $methods;
}

$tester = new CommandTester($command);
$tester->execute([]);
$all = $tester->getDisplay(true);
$tester->execute(['search' => 'And']);

echo json_encode([
    'nodes' => $map,
    'factory_methods' => $factoryMethods,
    'reference' => $all,
    'reference_and' => $tester->getDisplay(true),
], JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR), "\n";
