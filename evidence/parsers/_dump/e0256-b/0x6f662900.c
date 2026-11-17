
uint FUN_6f662900(void)

{
  int *piVar1;
  uint *puVar2;
  uint uVar3;
  uint in_ECX;
  
  uVar3 = FUN_6f17a710();
  if (DAT_6fbec494 != 0xffffffff) {
    piVar1 = (int *)(DAT_6fbec48c + (DAT_6fbec494 & uVar3) * 0xc);
    for (puVar2 = (uint *)piVar1[2]; 0 < (int)puVar2; puVar2 = *(uint **)(*piVar1 + 4 + (int)puVar2)
        ) {
      if ((*puVar2 == uVar3) && (puVar2[5] == in_ECX)) {
        return puVar2[0x18];
      }
    }
  }
  return 0;
}

